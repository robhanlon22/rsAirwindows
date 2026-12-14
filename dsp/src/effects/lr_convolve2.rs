//! LRConvolve2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("LRConvolve2", "rslrcw", &[Parameter::new("Soar", 0.0)]);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_soar] = params;
        let soar: f64 = 0.3 - f64::from(control_soar) * 0.3;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut out: f64 = 0.0;
            let in_l = f64::abs(input_sample_l) + soar * soar;
            let in_r = f64::abs(input_sample_r) + soar * soar;
            if input_sample_l > 0.0 && input_sample_r > 0.0 {
                out = f64::max(f64::sqrt(in_r / in_l) * in_l - soar, 0.0);
            }
            if input_sample_l < 0.0 && input_sample_r > 0.0 {
                out = f64::min(-f64::sqrt(in_r / in_l) * in_l + soar, 0.0);
            }
            if input_sample_l > 0.0 && input_sample_r < 0.0 {
                out = f64::min(-f64::sqrt(in_r / in_l) * in_l + soar, 0.0);
            }
            if input_sample_l < 0.0 && input_sample_r < 0.0 {
                out = f64::max(f64::sqrt(in_r / in_l) * in_l - soar, 0.0);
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
