//! PurestSaturation · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PurestSaturation",
    "rspusa",
    &[Parameter::new("Input", 0.1), Parameter::new("Output", 1.0)],
);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_input, control_output] = params;
        let input_gain = f64::from(control_input) * 10.0;
        let output_gain = f64::from(control_output);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            if input_gain != 1.0 {
                input_sample_l *= input_gain;
                input_sample_r *= input_gain;
            }
            input_sample_l = input_sample_l.clamp(-2.032610446872596, 2.032610446872596);
            let mut x: f64 = input_sample_l * input_sample_l;
            let mut temp: f64 = input_sample_l * x;
            input_sample_l -= temp * 0.125;
            temp *= x;
            input_sample_l += temp * 0.0078125;
            temp *= x;
            input_sample_l -= temp * 0.000244140625;
            temp *= x;
            input_sample_l += temp * 3.814697265625e-06;
            temp *= x;
            input_sample_l -= temp * 2.9802322387695312e-08;

            input_sample_r = input_sample_r.clamp(-2.032610446872596, 2.032610446872596);
            x = input_sample_r * input_sample_r;
            temp = input_sample_r * x;
            input_sample_r -= temp * 0.125;
            temp *= x;
            input_sample_r += temp * 0.0078125;
            temp *= x;
            input_sample_r -= temp * 0.000244140625;
            temp *= x;
            input_sample_r += temp * 3.814697265625e-06;
            temp *= x;
            input_sample_r -= temp * 2.9802322387695312e-08;

            if output_gain < 1.0 {
                input_sample_l *= output_gain;
                input_sample_r *= output_gain;
            }
            let mut expon: i32;
            expon = crate::noise::exponent(if precision.is_single() {
                f64::from(input_sample_l as f32)
            } else {
                input_sample_l
            });
            crate::noise::xorshift(&mut self.noise.left);
            input_sample_l += (f64::from(self.noise.left) - 2147483647.0)
                * (if precision.is_single() {
                    5.5e-36
                } else {
                    1.1e-44
                })
                * f64::powf(2.0, f64::from(expon + 62));
            expon = crate::noise::exponent(if precision.is_single() {
                f64::from(input_sample_r as f32)
            } else {
                input_sample_r
            });
            crate::noise::xorshift(&mut self.noise.right);
            input_sample_r += (f64::from(self.noise.right) - 2147483647.0)
                * (if precision.is_single() {
                    5.5e-36
                } else {
                    1.1e-44
                })
                * f64::powf(2.0, f64::from(expon + 62));
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
