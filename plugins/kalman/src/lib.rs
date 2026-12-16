//! Kalman · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, filters::kalman::Predictor, noise};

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
    filter: [Predictor; 2],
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
        let [amount, mix] = params.map(f64::from);
        let coefficient = 1.0 - amount.powf(2.0);
        let wet = mix * 2.0 - 1.0;
        let dry = (2.0 - mix * 2.0).min(1.0);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|ch| {
                let estimate = self.filter[ch].process(input[ch], coefficient);
                input[ch] * dry + estimate * wet * 0.777
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
