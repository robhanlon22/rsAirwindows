//! Three pairs of one-pole filters per sample. The first pair runs at
//! full rate, the next two alternate, and the last three rotate.
use crate::{math, ramp::Chase};

#[derive(Debug, Default)]
pub struct Bank {
    rotation: Rotation,
    channels: [[Pair; 6]; 2],
}

#[derive(Debug, Default)]
struct Pair {
    highpass: f64,
    lowpass: f64,
}

impl Pair {
    fn process(&mut self, mut sample: f64, low: f64, high: f64) -> f64 {
        self.highpass = math::one_pole(self.highpass, sample, high);
        sample -= self.highpass;
        self.lowpass = math::one_pole(self.lowpass, sample, low);
        self.lowpass
    }
}

impl Bank {
    pub fn process(&mut self, input: [f64; 2], low: [f64; 2], high: [f64; 2]) -> [f64; 2] {
        let stages = self.rotation.advance();
        std::array::from_fn(|ch| {
            let mut sample = input[ch];
            for i in stages {
                sample = self.channels[ch][i].process(sample, low[ch], high[ch]);
            }
            sample
        })
    }
}

#[derive(Debug, Default)]
pub struct Controls {
    lowpass: Chase,
    highpass: Chase,
    wet: Chase,
}

impl Controls {
    pub fn set(&mut self, low: f64, high: f64, wet: f64) {
        self.lowpass.set(low.powf(2.));
        self.highpass.set(high.powf(2.));
        self.wet.set(wet);
    }
    #[inline]
    pub fn advance(&mut self) -> [f64; 3] {
        [
            self.lowpass.advance(),
            self.highpass.advance(),
            self.wet.advance(),
        ]
    }
}

#[derive(Debug, Default)]
pub struct Rotation(usize);
impl Rotation {
    pub fn advance(&mut self) -> [usize; 3] {
        self.0 = (self.0 + 1) % 6;
        [0, 1 + self.0 % 2, 3 + self.0 % 3]
    }
}
