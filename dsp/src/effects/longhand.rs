//! Longhand · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Longhand",
    "rslonh",
    &[
        Parameter::new("Input", 0.445),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_input, control_output, control_dry_wet] = params;
        let input_gain = f64::powf(f64::from(control_input), 2.0) * 7.72;
        let output_gain = f64::from(control_output);
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            let mut dry_sample_l: f64 = input_sample_l;
            let mut dry_sample_r: f64 = input_sample_r;
            if input_gain != 1.0 {
                input_sample_l *= input_gain;
                input_sample_r *= input_gain;
                dry_sample_l *= input_gain;
                dry_sample_r *= input_gain;
            }
            let mut x: f64 = input_sample_l;
            x *= x;
            let mut temp: f64 = input_sample_l * x;
            input_sample_l -= temp * 0.16666666666666666;
            temp *= x;
            input_sample_l += temp * 0.008333333333333333;
            temp *= x;
            input_sample_l -= temp * 0.0001984126984126984;
            temp *= x;
            input_sample_l += temp * 2.7557319223985893e-06;
            temp *= x;
            input_sample_l -= temp * 2.505210838544172e-08;
            temp *= x;
            input_sample_l += temp * 1.6059043836821613e-10;
            temp *= x;
            input_sample_l -= temp * 7.647163731819816e-13;
            temp *= x;
            input_sample_l += temp * 2.8114572543455206e-15;
            temp *= x;
            input_sample_l -= temp * 8.22063524662433e-18;
            temp *= x;
            input_sample_l += temp * 1.957294106339126e-20;
            x = input_sample_r;
            x *= x;
            temp = input_sample_r * x;
            input_sample_r -= temp * 0.16666666666666666;
            temp *= x;
            input_sample_r += temp * 0.008333333333333333;
            temp *= x;
            input_sample_r -= temp * 0.0001984126984126984;
            temp *= x;
            input_sample_r += temp * 2.7557319223985893e-06;
            temp *= x;
            input_sample_r -= temp * 2.505210838544172e-08;
            temp *= x;
            input_sample_r += temp * 1.6059043836821613e-10;
            temp *= x;
            input_sample_r -= temp * 7.647163731819816e-13;
            temp *= x;
            input_sample_r += temp * 2.8114572543455206e-15;
            temp *= x;
            input_sample_r -= temp * 8.22063524662433e-18;
            temp *= x;
            input_sample_r += temp * 1.957294106339126e-20;
            if output_gain != 1.0 {
                input_sample_l *= output_gain;
                input_sample_r *= output_gain;
            }
            if wet != 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output_decorrelated([input_sample_l, input_sample_r], precision);
        }
    }
}
