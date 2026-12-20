//! Shared personality, saturation and output stages of the four-control preamps.
use super::{History, Tap};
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

#[derive(Debug, Default)]
struct Channel {
    history: History<33>,
    previous: f64,
}

#[derive(Debug, Default)]
pub struct Preamp<M> {
    channels: [Channel; 2],
    noise: noise::Stereo,
    levels: ramp::Controls<2>,
    color: Personality,
    model: std::marker::PhantomData<M>,
}

#[derive(Debug)]
struct Settings {
    threshold: f64,
    hardness: f64,
    breakup: f64,
    personality: f64,
    active: bool,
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
            active: personality > 0.,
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

impl Channel {
    fn color<M: Model>(&mut self, input: f64, settings: &Settings) -> f64 {
        if settings.active {
            self.history.color(input, settings.personality, M::RESPONSE)
        } else {
            input
        }
    }

    fn process<M: Model>(&mut self, input: f64, settings: &Settings, random: u32) -> f64 {
        let driven = input * settings.drive;
        let shaped = if M::SATURATE_FIRST {
            self.color::<M>(settings.saturate(driven), settings)
        } else {
            settings.saturate(self.color::<M>(driven, settings))
        };
        let smear = f64::from(random) / noise::UINT_MAX * M::SMEAR;
        let output = (shaped * (1.0 - smear) + self.previous * smear) * settings.output;
        // Crystal remembers the sample before the output blend.
        self.previous = if M::FEEDBACK { output } else { shaped };
        output
    }
}

impl<M: Model> Kernel<4> for Preamp<M> {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let mut settings = Settings::new::<M>(params);
        let color = settings.personality;
        let levels = [settings.drive, settings.output];
        for (l, r) in left.iter_mut().zip(right) {
            (settings.personality, settings.active) =
                self.color.follow(color, rate, M::RESPONSE.len());
            [settings.drive, settings.output] = self.levels.follow(levels, rate);
            let [a, b] = self.noise.input(*l, *r);
            let processed = [
                self.channels[0].process::<M>(a, &settings, self.noise.left),
                self.channels[1].process::<M>(b, &settings, self.noise.right),
            ];
            [*l, *r] = self.noise.output(processed, precision);
        }
    }
}
