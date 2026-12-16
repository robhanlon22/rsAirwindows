//! Wolfbot · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, filters::kalman::Predictor, math, noise};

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
    high: [Predictor; 2],
    low: [Predictor; 2],
    noise: noise::Stereo,
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = math::scale(sample_rate);
        let high = 1.0 - 0.004225 / scale;
        let low = 1.0 - 0.954529 / scale;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|ch| {
                let highpass = input[ch] + self.high[ch].process(input[ch], high) * -0.777;
                let band = self.low[ch].process(highpass, low);
                (band * 0.7943).sin() * 1.2589
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
