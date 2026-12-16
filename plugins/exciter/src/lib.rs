//! Exciter · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, biquad, noise};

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
    noise: noise::Stereo,
    filter: biquad::Stereo,
}

// Feedback follows Q. The numerator uses a fixed gain instead.
#[derive(Default)]
struct ExciterBand;
impl airwindows_dsp::filters::Response for ExciterBand {
    fn numerator(k: f64, norm: f64, _: f64) -> [f64; 3] {
        let gain = k / 0.7071 * norm;
        [gain, 0.0, -gain]
    }
}

fn excite_band(x: f64, boost: f64) -> f64 {
    use std::f64::consts::PI;
    let driven = (x * boost).clamp(-PI, PI);
    ((driven - driven.sin()) * boost).clamp(-PI, PI).sin()
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[freq, excite] = params;
        let center = (f64::from(freq) * 7000.0 + 8000.0) / rate;
        let resonance = f64::from(freq + excite) + 0.7071;
        self.filter.tune::<ExciterBand>(center, resonance);
        let boost = f64::from(excite).powf(2.0) * 16.0;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let band = [self.filter.left(input[0]), self.filter.right(input[1])];
            let output =
                std::array::from_fn(|i| (input[i] - excite_band(band[i], boost)).clamp(-1.0, 1.0));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
