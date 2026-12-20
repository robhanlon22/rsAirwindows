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
    fn process(&mut self, mut sample: f64, low: math::Lowpass, high: math::Lowpass) -> f64 {
        sample -= high.process(&mut self.highpass, sample);
        low.process(&mut self.lowpass, sample)
    }
}

impl Bank {
    /// CStrip2 suspends all six pairs together. Keep the rotation while
    /// letting each quiet side decay between brief activations.
    pub fn release(&mut self, missed: [usize; 2]) {
        for (channel, frames) in self.channels.iter_mut().zip(missed) {
            if frames > 0 {
                let gain = crate::stages::release_gain(frames);
                for pair in channel {
                    pair.highpass = crate::noise::flush_tiny(pair.highpass * gain);
                    pair.lowpass = crate::noise::flush_tiny(pair.lowpass * gain);
                }
            }
        }
    }

    pub fn process(&mut self, input: [f64; 2], low: [f64; 2], high: [f64; 2]) -> [f64; 2] {
        self.process_at(input, low, high, 44100.)
    }

    pub fn process_at(
        &mut self,
        input: [f64; 2],
        low: [f64; 2],
        high: [f64; 2],
        rate: f64,
    ) -> [f64; 2] {
        let stages = self.rotation.advance();
        std::array::from_fn(|ch| {
            let mut sample = input[ch];
            let low = math::Lowpass::new(low[ch], rate);
            let high = math::Lowpass::new(high[ch], rate);
            for i in stages {
                sample = self.channels[ch][i].process(sample, low, high);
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
        self.set_at(low, high, wet, 44100.);
    }
    pub fn set_at(&mut self, low: f64, high: f64, wet: f64, rate: f64) {
        self.lowpass.set_at(low.powf(2.), rate);
        self.highpass.set_at(high.powf(2.), rate);
        self.wet.set_at(wet, rate);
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
