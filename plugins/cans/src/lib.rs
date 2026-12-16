//! Cans · Airwindows (MIT)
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

impl Kernel<5> for State {
    fn reset(&mut self) {
        self.0.reset();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[room, diffuse, damping, crossfeed, wet] = params;
        let settings = [diffuse, damping, crossfeed, wet].map(f64::from);
        self.0
            .render(precision, rate, MODES.index(room), settings, left, right);
    }
}
