//! Fracture · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Fracture",
    "rsfrct",
    &[
        Parameter::new("Drive", 0.25).linear(0.0, 4.0),
        Parameter::new("Fracture", 0.5).curve(|x| (x * 2.999).floor() + 1.0),
        Parameter::new("Out Lvl", 1.0).decibels(),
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
        let &[control_drive, control_fracture, control_out_lvl, control_dry_wet] = params;
        let mut density: f64 = f64::from(control_drive * 4.0f32);
        let fracture = (f64::from(control_fracture) * 2.999 + 1.0) * 3.14159265358979;
        let output = f64::from(control_out_lvl);
        let wet = f64::from(control_dry_wet);
        let dry: f64 = 1.0 - wet;
        let mut bridgerectifier: f64;
        density = density * f64::abs(density);
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut dry_sample_l: f64;
        let mut dry_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            dry_sample_l = input_sample_l;
            dry_sample_r = input_sample_r;
            input_sample_l *= density;
            input_sample_r *= density;
            bridgerectifier = f64::abs(input_sample_l) * fracture;
            if bridgerectifier > fracture {
                bridgerectifier = fracture;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if input_sample_l > 0.0 {
                input_sample_l = bridgerectifier;
            } else {
                input_sample_l = -bridgerectifier;
            }
            bridgerectifier = f64::abs(input_sample_r) * fracture;
            if bridgerectifier > fracture {
                bridgerectifier = fracture;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if input_sample_r > 0.0 {
                input_sample_r = bridgerectifier;
            } else {
                input_sample_r = -bridgerectifier;
            }
            input_sample_l *= output;
            input_sample_r *= output;
            input_sample_l = dry_sample_l * dry + input_sample_l * wet;
            input_sample_r = dry_sample_r * dry + input_sample_r * wet;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
