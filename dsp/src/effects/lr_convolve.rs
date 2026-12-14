//! LRConvolve · Airwindows (MIT)
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("LRConvolve", "rslrcv", &[]);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut out: f64 = 0.0;
            if input_sample_l > 0.0 && input_sample_r > 0.0 {
                out = f64::sqrt(f64::abs(input_sample_l) * f64::abs(input_sample_r));
            }
            if input_sample_l < 0.0 && input_sample_r > 0.0 {
                out = -f64::sqrt(f64::abs(input_sample_l) * f64::abs(input_sample_r));
            }
            if input_sample_l > 0.0 && input_sample_r < 0.0 {
                out = -f64::sqrt(f64::abs(input_sample_l) * f64::abs(input_sample_r));
            }
            if input_sample_l < 0.0 && input_sample_r < 0.0 {
                out = f64::sqrt(f64::abs(input_sample_l) * f64::abs(input_sample_r));
            }
            input_sample_l = {
                input_sample_r = out;
                input_sample_r
            };
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
