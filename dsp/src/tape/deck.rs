//! ToTape's stereo and mono transports share the same bias and head response.
//! Only stereo couples the two speed changes. Mono advances its own dither
//! sequence once per frame, including in double-precision sessions.

use super::{Bias, BiasHistory, Flutter, HeadBump, Transport};
use crate::{math, noise};

#[derive(Debug)]
pub struct Recording {
    flutter: Flutter,
    bias: Bias,
}

impl Recording {
    pub fn new(depth: f32, speed: f32, bias: f32, scale: f64) -> Self {
        Self {
            flutter: Flutter::new(depth, speed, scale),
            bias: Bias::new(bias, scale),
        }
    }
}

#[derive(Debug, Default)]
pub struct StereoDeck {
    transport: [Transport; 2],
    bias: [BiasHistory; 2],
    pub head: HeadBump,
    pub noise: noise::Stereo,
}

impl StereoDeck {
    pub fn reset(&mut self) {
        for head in &mut self.transport {
            head.reset();
        }
        self.bias = Default::default();
        self.head = Default::default();
        self.noise = Default::default();
    }

    /// The stereo control squares the normalized value in single precision.
    pub fn tune(&mut self, amount: f32, frequency: f32, rate: f64, frames: usize) {
        let hz = f64::from(frequency * frequency) * 175.0 + 25.0;
        self.head.tune(amount, hz / rate, math::scale(rate), frames);
    }

    pub fn record(&mut self, input: [f64; 2], settings: &Recording) -> [f64; 2] {
        let frame = settings
            .flutter
            .stereo(&mut self.transport, input, &mut self.noise);
        std::array::from_fn(|i| settings.bias.process(frame[i], &mut self.bias[i]))
    }
}

const MONO_SEED: u32 = 123_456_789;

#[derive(Debug)]
pub struct MonoDeck {
    transport: Transport,
    bias: BiasHistory,
    head: HeadBump,
    pub seed: u32,
}

impl Default for MonoDeck {
    fn default() -> Self {
        Self {
            transport: Default::default(),
            bias: Default::default(),
            head: Default::default(),
            seed: MONO_SEED,
        }
    }
}

impl MonoDeck {
    pub fn reset(&mut self) {
        self.transport.reset();
        self.bias = Default::default();
        self.head = Default::default();
        self.seed = MONO_SEED;
    }

    /// The mono AU uses a linear frequency control rounded to f32 in hertz.
    pub fn tune(&mut self, amount: f32, frequency: f32, rate: f64, frames: usize) {
        let hz = (25.0 + f64::from(frequency) * 175.0) as f32;
        self.head
            .tune(amount, f64::from(hz) / rate, math::scale(rate), frames);
    }

    pub fn input(&self, sample: f64) -> f64 {
        noise::denormal(sample, self.seed)
    }

    pub fn record(&mut self, sample: f64, settings: &Recording) -> f64 {
        let delayed = settings
            .flutter
            .mono(&mut self.transport, sample, self.seed);
        settings.bias.process(delayed, &mut self.bias)
    }

    pub fn bump(&mut self, sample: f64) -> f64 {
        self.head.left(sample)
    }

    pub fn output(&mut self, mut sample: f64) -> f64 {
        noise::xorshift(&mut self.seed);
        noise::dither(&mut sample, self.seed, 5.5e-36);
        sample
    }
}
