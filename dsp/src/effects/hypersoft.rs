//! Hypersoft · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Hypersoft",
    "rshpso",
    &[
        Parameter::new("Input", 0.5),
        Parameter::new("Depth", 0.5),
        Parameter::new("Bright", 0.5),
        Parameter::new("Output", 0.5),
    ],
);

#[derive(Debug, Default)]
struct State {
    last_sample_l: f64,
    last_sample_r: f64,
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
        let &[control_input, control_depth, control_bright, control_output] = params;
        let mut input_gain = f64::from(control_input) * 2.0;
        if input_gain > 1.0 {
            input_gain *= input_gain;
        } else {
            input_gain = 1.0 - f64::powf(1.0 - input_gain, 2.0);
        }
        let stages: i32 = (f64::from(control_depth) * 12.0) as i32 + 2;
        let bright: f64 = (1.0 - f64::from(control_bright)) * 0.15;
        let mut output_gain = f64::from(control_output) * 2.0;
        if output_gain > 1.0 {
            output_gain *= output_gain;
        } else {
            output_gain = 1.0 - f64::powf(1.0 - output_gain, 2.0);
        }
        output_gain *= 0.68;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            input_sample_l *= input_gain;
            input_sample_r *= input_gain;
            input_sample_l = f64::sin(input_sample_l);
            input_sample_l += f64::sin(input_sample_l * 2.0) / 2.0;
            input_sample_r = f64::sin(input_sample_r);
            input_sample_r += f64::sin(input_sample_r * 2.0) / 2.0;
            {
                let mut count: i32 = 2;
                while count < stages {
                    input_sample_l += f64::sin(input_sample_l * f64::from(count))
                        / f64::powf(f64::from(count), 3.0)
                        * f64::max(
                            0.0,
                            1.0 - f64::abs(
                                (input_sample_l - self.last_sample_l)
                                    * bright
                                    * f64::from(i32::wrapping_mul(count, count)),
                            ),
                        );
                    input_sample_r += f64::sin(input_sample_r * f64::from(count))
                        / f64::powf(f64::from(count), 3.0)
                        * f64::max(
                            0.0,
                            1.0 - f64::abs(
                                (input_sample_r - self.last_sample_r)
                                    * bright
                                    * f64::from(i32::wrapping_mul(count, count)),
                            ),
                        );
                    count += 1;
                }
            }
            self.last_sample_l = input_sample_l;
            self.last_sample_r = input_sample_r;
            input_sample_l *= output_gain;
            input_sample_r *= output_gain;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
