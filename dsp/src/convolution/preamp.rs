//! Shared personality, saturation and output stages of the four-control preamps.
use super::{StereoHistory, Tap};
use crate::{Kernel, Precision, noise, ramp};

pub trait Model: Default + Send {
    const RESPONSE: &'static [Tap];
    const SMEAR: f64;
    const SATURATE_FIRST: bool = false;
    const FEEDBACK: bool = true;

    fn personality(control: f64) -> f64 {
        control * 3.0
    }
    fn compensate(gain: f64, personality: f64) -> f64;
}

/// Drive is recorded into the taps, so after a change to zero the
/// impulse response must finish before the convolution may be skipped.
#[derive(Debug, Default)]
pub struct Personality {
    drive: ramp::Control,
    tail: usize,
}

impl Personality {
    #[inline]
    pub fn follow(&mut self, target: f64, rate: f64, taps: usize) -> (f64, bool) {
        let drive = self.drive.at_rate(target, rate);
        let active = drive > 0. || self.tail > 0;
        self.tail = if drive > 0. {
            taps
        } else {
            self.tail.saturating_sub(1)
        };
        (drive, active)
    }
}

/// Keep the memoryless saturation at the session rate. Only the
/// coloration contributed by the original tap history, compression
/// or one-tick feedback passes through the conversion filters.
/// Each clock follows its own gain changes, including during a fade.
pub type Colored<T, F> = crate::resample::Calibrated<T, 4, (), 44100, Branches<F>>;
pub trait Transfer: Default + Send {
    fn sample(&mut self, frame: [f64; 2], params: &[f32; 4], rate: f64) -> [f64; 2];
}

#[derive(Debug, Default)]
pub struct Branches<F>([F; 2]);
impl<F: Transfer> crate::resample::Routing<4> for Branches<F> {
    #[inline]
    fn direct<R: crate::resample::Direct<4>>(
        &mut self,
        input: [f64; 2],
        p: &[f32; 4],
        rate: f64,
        design: bool,
    ) -> [f64; 2] {
        self.0[usize::from(design)].sample(input, p, rate)
    }
}

pub type Preamp<M> = ramp::Continuous<Colored<Core<M>, Saturator<M>>, 4, 1>;

#[derive(Debug, Default)]
pub struct Core<M> {
    history: StereoHistory<33>,
    previous: [f64; 2],
    noise: noise::Stereo,
    levels: ramp::Levels<2>,
    color: Personality,
    model: std::marker::PhantomData<M>,
}

#[derive(Debug, Default)]
pub struct Saturator<M>(ramp::Levels<2>, std::marker::PhantomData<M>);

impl<M: Model> Transfer for Saturator<M> {
    #[inline]
    fn sample(&mut self, input: [f64; 2], params: &[f32; 4], rate: f64) -> [f64; 2] {
        let s = Settings::new::<M>(params);
        let [drive, output] = self.0.follow([s.drive, s.output], rate);
        input.map(|x| s.saturate(x * drive) * output)
    }
}

#[derive(Debug)]
struct Settings {
    threshold: f64,
    hardness: f64,
    breakup: f64,
    personality: f64,
    drive: f64,
    output: f64,
}

fn boost(value: f64) -> f64 {
    if value > 1.0 { value * value } else { value }
}

impl Settings {
    #[expect(
        clippy::approx_constant,
        reason = "Keep the original rounded breakup angle"
    )]
    fn new<M: Model>(params: &[f32; 4]) -> Self {
        let [threshold, color, drive, output] = params.map(f64::from);
        let personality = boost(M::personality(color)).sqrt();
        Self {
            threshold,
            hardness: if threshold < 1.0 {
                1.0 / (1.0 - threshold)
            } else {
                1e21
            },
            breakup: (1.0 - threshold / 2.0) * 3.14159265358979,
            personality,
            drive: M::compensate(boost(drive * 3.0), personality),
            output,
        }
    }

    fn saturate(&self, input: f64) -> f64 {
        if input.abs() <= self.threshold {
            return input;
        }
        let angle = (input.abs() - self.threshold) * self.hardness;
        (angle.min(self.breakup).sin() / self.hardness + self.threshold).copysign(input)
    }
}

impl<M: Model> Kernel<4> for Core<M> {
    const GROUP_TICKS: bool = true;

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let s = Settings::new::<M>(params);
        for (l, r) in left.iter_mut().zip(right) {
            let (personality, active) = self.color.follow(s.personality, rate, M::RESPONSE.len());
            let [drive, output] = self.levels.follow([s.drive, s.output], rate);
            let mut frame = self.noise.high_gain_input(*l, *r).map(|x| x * drive);
            if M::SATURATE_FIRST {
                frame = frame.map(|x| s.saturate(x));
            }
            if active {
                frame = self.history.color_scaled(frame, personality, M::RESPONSE);
            }
            if !M::SATURATE_FIRST {
                frame = frame.map(|x| s.saturate(x));
            }
            for (ch, seed) in [self.noise.left, self.noise.right].into_iter().enumerate() {
                let smear = f64::from(seed) / noise::UINT_MAX * M::SMEAR;
                let x = frame[ch];
                let y = (x * (1. - smear) + self.previous[ch] * smear) * output;
                // Crystal remembers the sample before the output blend.
                self.previous[ch] = if M::FEEDBACK { y } else { x };
                frame[ch] = y;
            }
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
