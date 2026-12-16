//! Channel6 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, console::channel, math, noise};
use metadata::MODES;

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

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    bank: usize,
    bass: [[f64; 2]; 2],
    previous: [f64; 2],
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[desk, drive, output] = params;
        let trim = f64::from(output);
        let scale = math::scale(rate);
        let model = channel::Model::new(MODES.index(desk), scale);
        let density = f64::from(drive).powf(2.0);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let bank = self.bank;
            self.bank ^= 1;
            let output = std::array::from_fn(|i| {
                let bass = &mut self.bass[bank][i];
                let dry = channel::highpass(input[i], bass, model.bass);
                let driven = dry * (1.0 - density) + channel::spiral(dry) * density;
                let limited = channel::limit(driven, self.previous[i], model.slew / scale);
                self.previous[i] = limited;
                limited * trim
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
