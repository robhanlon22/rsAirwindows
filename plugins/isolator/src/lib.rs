//! Isolator · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, filters, math};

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
struct State(filters::regions::Isolator);

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [cutoff, high, low] = params.map(f64::from);
        let bypass = cutoff == 1.0 && high == 0.0 && low == 1.0;
        let scale = math::scale(sample_rate);
        let frequency = (cutoff.powf(2.0 * scale.sqrt()) * 0.4999).max(0.001);
        let gains = (!bypass).then_some([high, low]);
        self.0.render(precision, frequency, gains, left, right);
    }
}
