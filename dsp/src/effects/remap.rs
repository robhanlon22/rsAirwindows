//! Remap · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Remap",
    "rsrema",
    &[
        Parameter::new("Remap", 0.5),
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
        let &[control_remap, control_output, control_dry_wet] = params;
        let drive = f64::from(control_remap) * 0.5;
        let gain: f64 = (drive + 0.2) * 8.0;
        let out = f64::from(control_output);
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            let mut gaintrim_l = f64::abs(input_sample_l);
            let mut gaintrim_r = f64::abs(input_sample_r);
            let mut bridgerectifier_l: f64 = gaintrim_l * gain;
            let mut bridgerectifier_r: f64 = gaintrim_r * gain;
            if gaintrim_l > 1.0 {
                gaintrim_l = 1.0;
            } else {
                gaintrim_l *= gaintrim_l;
            }
            if gaintrim_r > 1.0 {
                gaintrim_r = 1.0;
            } else {
                gaintrim_r *= gaintrim_r;
            }
            if input_sample_l > 1.57079633 {
                bridgerectifier_l = 1.0 - (1.0 - f64::sin(bridgerectifier_l));
            } else {
                bridgerectifier_l = f64::sin(bridgerectifier_l);
            }
            if input_sample_r > 1.57079633 {
                bridgerectifier_r = 1.0 - (1.0 - f64::sin(bridgerectifier_r));
            } else {
                bridgerectifier_r = f64::sin(bridgerectifier_r);
            }
            if input_sample_l > 0.0 {
                input_sample_l -= bridgerectifier_l * gaintrim_l * drive;
            } else {
                input_sample_l += bridgerectifier_l * gaintrim_l * drive;
            }
            if input_sample_r > 0.0 {
                input_sample_r -= bridgerectifier_r * gaintrim_r * drive;
            } else {
                input_sample_r += bridgerectifier_r * gaintrim_r * drive;
            }
            if out < 1.0 {
                input_sample_l *= out;
                input_sample_r *= out;
            }
            if wet < 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
