//! ContentHideD · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

#[derive(Debug)]
struct State {
    demotimer: f64,
    fpd: u32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            demotimer: 0.0,
            fpd: 123456789,
        }
    }
}

impl State {
    fn next_gain(&mut self, step: f64) -> f64 {
        self.demotimer -= step;
        let duck = if self.demotimer < 441.0 {
            1.0 - self.demotimer / 441.0
        } else if self.demotimer > 44100.0 {
            (self.demotimer - 44100.0) / 441.0
        } else {
            0.0
        };
        if self.demotimer < 1.0 || self.demotimer > 441000.0 {
            let random = f64::from(self.fpd) / noise::UINT_MAX;
            self.demotimer = 100000.0 * (random + 2.0);
        }
        noise::xorshift(&mut self.fpd);
        ((1.0 - duck.min(1.0)) * 1.57).sin()
    }
}
impl Kernel<0> for State {
    fn render(
        &mut self,
        _precision: Precision,
        sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let step = 1.0 / math::scale(sample_rate);
        for (l, r) in left.iter_mut().zip(right) {
            let gain = self.next_gain(step);
            *l *= gain;
            *r *= gain;
        }
    }
}
