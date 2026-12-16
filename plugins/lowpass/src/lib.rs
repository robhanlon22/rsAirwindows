//! Lowpass · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, math};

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

use airwindows_dsp::adaptive_cut::{Filter, Settings};

#[derive(Default)]
struct State(Filter);

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[frequency, tightness, wet] = params;
        let frequency = f64::from(frequency);
        let cutoff = (frequency.powf(2.0) + frequency) / 2.0 / math::scale(rate);
        let settings = Settings::new(cutoff, tightness, wet);
        self.0
            .process(precision, settings, left, right, |_, low| low);
    }
}
