//! CansAW · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, reverb};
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
struct State(reverb::four::Headphones);

impl Kernel<1> for State {
    fn reset(&mut self) {
        self.0.reset();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        // Diffusion stays fixed. Each seating position sets damping, crossfeed and mix.
        const SEATS: [[f64; 4]; 4] = [
            [0.89402, 0.538307, 0.183726, 0.0],
            [0.89402, 0.538307, 0.183726, 0.31938],
            [0.89402, 0.640114, 0.366477, 0.395308],
            [0.89402, 0.308438, 0.318292, 0.853204],
        ];
        let seat = SEATS[MODES.index(params[0])];
        self.0.render(precision, rate, 3, seat, left, right);
    }
}
