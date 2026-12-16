//! Flutter · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, math, noise, tape};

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

#[derive(Debug, Default)]
struct State {
    transport: tape::LinkedFlutter<1000>,
    noise: noise::Stereo,
}

impl Kernel<1> for State {
    fn reset(&mut self) {
        self.transport.reset();
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = tape::LinkedSettings::new(params[0], math::scale(sample_rate));
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let frame = self.transport.process(dry, self.noise.left, &settings);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
