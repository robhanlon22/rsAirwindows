//! Shared personality, saturation and output stages of the four-control preamps.
use super::{History, Tap};
use crate::{Kernel, Precision, noise, stages};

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

#[derive(Debug, Default)]
struct Channel {
    history: History<33>,
    previous: f64,
}

#[derive(Debug, Default)]
pub struct Preamp<M> {
    channels: [Channel; 2],
    noise: noise::Stereo,
    idle: stages::TapIdle,
    silence: stages::StereoSilence,
    model: std::marker::PhantomData<M>,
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

impl Channel {
    fn color<M: Model>(&mut self, input: f64, personality: f64) -> f64 {
        if personality > 0.0 {
            self.history.color(input, personality, M::RESPONSE)
        } else {
            input
        }
    }

    fn process<M: Model>(&mut self, input: f64, settings: &Settings, random: u32) -> f64 {
        let driven = input * settings.drive;
        let shaped = if M::SATURATE_FIRST {
            self.color::<M>(settings.saturate(driven), settings.personality)
        } else {
            settings.saturate(self.color::<M>(driven, settings.personality))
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
        _rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = Settings::new::<M>(params);
        // Zero personality bypasses the response. Keep the output smoother
        // running, and preserve the taps across brief changes.
        let quiet = self.silence.count_block([left, right]);
        let expired = self
            .idle
            .retire(settings.personality > 0.0, left.len(), quiet);
        for (channel, clear) in self.channels.iter_mut().zip(expired) {
            if clear {
                channel.history = History::default();
            }
        }
        for (l, r) in left.iter_mut().zip(right) {
            let [a, b] = self.noise.input(*l, *r);
            let processed = [
                self.channels[0].process::<M>(a, &settings, self.noise.left),
                self.channels[1].process::<M>(b, &settings, self.noise.right),
            ];
            [*l, *r] = self.noise.output(processed, precision);
        }
    }
}
