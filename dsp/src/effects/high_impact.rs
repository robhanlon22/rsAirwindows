//! HighImpact · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "HighImpact",
    "rshimp",
    &[
        Parameter::new("Impact", 0.0),
        Parameter::new("Output Level", 0.0),
        Parameter::new("Dry/Wet", 0.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
    last_sample_l: f64,
    last_sample_r: f64,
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
        let &[control_impact, control_output_level, control_dry_wet] = params;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut dry_sample_l: f64;
        let mut dry_sample_r: f64;
        let density = f64::from(control_impact) * 5.0;
        let mut out: f64 = density / 5.0;
        let sustain: f64 = 1.0 - 1.0 / (1.0 + density * f64::from(control_impact));
        let mut bridgerectifier: f64;
        let mut count: f64;
        let output = f64::from(control_output_level);
        let wet = f64::from(control_dry_wet);
        let dry: f64 = 1.0 - wet;
        let mut clamp: f64;
        let threshold: f64 = 1.25 - out;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            dry_sample_l = input_sample_l;
            dry_sample_r = input_sample_r;
            count = density;
            while count > 1.0 {
                bridgerectifier = f64::abs(input_sample_l) * 1.57079633;
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                bridgerectifier = f64::sin(bridgerectifier);
                if input_sample_l > 0.0 {
                    input_sample_l = bridgerectifier;
                } else {
                    input_sample_l = -bridgerectifier;
                }
                bridgerectifier = f64::abs(input_sample_r) * 1.57079633;
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                bridgerectifier = f64::sin(bridgerectifier);
                if input_sample_r > 0.0 {
                    input_sample_r = bridgerectifier;
                } else {
                    input_sample_r = -bridgerectifier;
                }
                count -= 1.0;
            }
            while out > 1.0 {
                out -= 1.0;
            }
            bridgerectifier = f64::abs(input_sample_l) * 1.57079633;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            if density > 0.0 {
                bridgerectifier = f64::sin(bridgerectifier);
            } else {
                bridgerectifier = 1.0 - f64::cos(bridgerectifier);
            }
            if input_sample_l > 0.0 {
                input_sample_l = input_sample_l * (1.0 - out) + bridgerectifier * out;
            } else {
                input_sample_l = input_sample_l * (1.0 - out) - bridgerectifier * out;
            }
            bridgerectifier = f64::abs(input_sample_r) * 1.57079633;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            if density > 0.0 {
                bridgerectifier = f64::sin(bridgerectifier);
            } else {
                bridgerectifier = 1.0 - f64::cos(bridgerectifier);
            }
            if input_sample_r > 0.0 {
                input_sample_r = input_sample_r * (1.0 - out) + bridgerectifier * out;
            } else {
                input_sample_r = input_sample_r * (1.0 - out) - bridgerectifier * out;
            }
            bridgerectifier = f64::abs(input_sample_l) * 1.57079633;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = 1.0 - f64::cos(bridgerectifier);
            if input_sample_l > 0.0 {
                input_sample_l = input_sample_l * (1.0 - sustain) + bridgerectifier * sustain;
            } else {
                input_sample_l = input_sample_l * (1.0 - sustain) - bridgerectifier * sustain;
            }
            bridgerectifier = f64::abs(input_sample_r) * 1.57079633;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = 1.0 - f64::cos(bridgerectifier);
            if input_sample_r > 0.0 {
                input_sample_r = input_sample_r * (1.0 - sustain) + bridgerectifier * sustain;
            } else {
                input_sample_r = input_sample_r * (1.0 - sustain) - bridgerectifier * sustain;
            }
            clamp = input_sample_l - self.last_sample_l;
            if clamp > threshold {
                input_sample_l = self.last_sample_l + threshold;
            }
            if -clamp > threshold {
                input_sample_l = self.last_sample_l - threshold;
            }
            self.last_sample_l = input_sample_l;
            clamp = input_sample_r - self.last_sample_r;
            if clamp > threshold {
                input_sample_r = self.last_sample_r + threshold;
            }
            if -clamp > threshold {
                input_sample_r = self.last_sample_r - threshold;
            }
            self.last_sample_r = input_sample_r;
            if output < 1.0 {
                input_sample_l *= output;
                input_sample_r *= output;
            }
            if wet < 1.0 {
                input_sample_l = dry_sample_l * dry + input_sample_l * wet;
                input_sample_r = dry_sample_r * dry + input_sample_r * wet;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
