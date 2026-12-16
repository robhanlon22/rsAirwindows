//! GalacticVibe · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, math, noise, reverb::galactic::Vibrato};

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
    vibrato: Vibrato,
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [drift, wet] = params.map(f64::from);
        let drift = drift.powf(3.0) * 0.001;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let modulated = self.vibrato.process(dry, drift, self.noise.left);
            [*l, *r] = self.noise.output(math::mix(dry, modulated, wet), precision);
        }
    }
}
