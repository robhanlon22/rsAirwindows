//! Monitoring · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, monitor::Monitor, quantize::Benford};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Monitoring, _>(metadata::METADATA);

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
struct Monitoring(Monitor<Benford>);

impl Kernel<1> for Monitoring {
    fn reset(&mut self) {
        self.0.reset();
    }

    fn render(
        &mut self,
        _: Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        // The first release reuses its initial denormal seeds on every sample.
        self.0
            .listen(rate, params, left, right, |noise, l, r| noise.input(l, r));
    }
}
