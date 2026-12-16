//! HighGlossDither · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, dither::Phase, listening::HighGloss, noise};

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
    gloss: HighGloss,
    phase: Phase,
    noise: noise::Stereo,
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        _precision: Precision,
        _sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        const SCALE: f64 = 8_388_608.0;
        for (l, r) in left.iter_mut().zip(right) {
            let offset = self.gloss.offset(self.phase);
            self.phase.advance();
            [*l, *r] = self
                .noise
                .input(*l, *r)
                .map(|sample| (sample * SCALE + offset).floor() / SCALE);
        }
    }
}
