//! Holt · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision, console::curve, filters::holt::Cascade, math, noise,
};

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
    noise: noise::Stereo,
    forecast: Cascade<4>,
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [frequency, resonance, poles, output, wet] = params.map(f64::from);
        self.forecast
            .tune(frequency, resonance, poles, 1e-05, left.len());
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let processed = self
                .forecast
                .process(dry)
                .map(|x| curve::spiral((x * output).clamp(-1.2533141373155, 1.2533141373155)));
            [*l, *r] = self.noise.output(math::mix(dry, processed, wet), precision);
        }
    }
}
