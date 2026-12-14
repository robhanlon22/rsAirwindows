//! SquareRoot · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "SquareRoot",
    "rssqrt",
    &[
        Parameter::new("In", 0.5),
        Parameter::new("Soar", 0.0),
        Parameter::new("Out", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_in_val, control_soar, control_out, control_dry_wet] = params;
        let mut in_val = f64::from(control_in_val) * 2.0;
        in_val *= in_val;
        let soar: f64 = 0.3 - f64::from(control_soar) * 0.3;
        let mut out = f64::from(control_out) * 2.0;
        out *= out;
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            if in_val != 1.0 {
                input_sample_l *= in_val;
                input_sample_r *= in_val;
            }
            let mut temp = f64::abs(input_sample_l) + soar * soar;
            if input_sample_l > 0.0 {
                input_sample_l = f64::max(f64::sqrt(1.0 / temp) * temp - soar, 0.0);
            }
            if input_sample_l < 0.0 {
                input_sample_l = f64::min(-f64::sqrt(1.0 / temp) * temp + soar, 0.0);
            }
            temp = f64::abs(input_sample_r) + soar * soar;
            if input_sample_r > 0.0 {
                input_sample_r = f64::max(f64::sqrt(1.0 / temp) * temp - soar, 0.0);
            }
            if input_sample_r < 0.0 {
                input_sample_r = f64::min(-f64::sqrt(1.0 / temp) * temp + soar, 0.0);
            }
            if out != 1.0 {
                input_sample_l *= out;
                input_sample_r *= out;
            }
            if wet != 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
