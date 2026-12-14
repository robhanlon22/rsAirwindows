//! Loud · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Loud",
    "rsloud",
    &[
        Parameter::new("Boost", 0.0),
        Parameter::new("Output Level", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    last_sample_l: f64,
    last_sample_r: f64,
    noise: crate::noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_boost, control_output_level, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let boost = f64::powf(f64::from(control_boost) + 1.0, 5.0);
        let output = f64::from(control_output_level);
        let wet = f64::from(control_dry_wet);
        let dry: f64 = 1.0 - wet;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut dry_sample_l: f64;
        let mut dry_sample_r: f64;
        let mut clamp: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            dry_sample_l = input_sample_l;
            dry_sample_r = input_sample_r;
            input_sample_l *= boost;
            clamp = input_sample_l - self.last_sample_l;
            if clamp > 0.0 {
                input_sample_l = -(input_sample_l - 1.0);
                input_sample_l *= 1.2566108;
                input_sample_l = input_sample_l.clamp(0.0, 3.141527);
                input_sample_l = f64::sin(input_sample_l) * overallscale;
                if clamp > input_sample_l {
                    clamp = input_sample_l;
                }
            }
            if clamp < 0.0 {
                input_sample_l += 1.0;
                input_sample_l *= 1.2566108;
                input_sample_l = input_sample_l.clamp(0.0, 3.141527);
                input_sample_l = -f64::sin(input_sample_l) * overallscale;
                if clamp < input_sample_l {
                    clamp = input_sample_l;
                }
            }
            input_sample_l = self.last_sample_l + clamp;
            self.last_sample_l = input_sample_l;
            input_sample_r *= boost;
            clamp = input_sample_r - self.last_sample_r;
            if clamp > 0.0 {
                input_sample_r = -(input_sample_r - 1.0);
                input_sample_r *= 1.2566108;
                input_sample_r = input_sample_r.clamp(0.0, 3.141527);
                input_sample_r = f64::sin(input_sample_r) * overallscale;
                if clamp > input_sample_r {
                    clamp = input_sample_r;
                }
            }
            if clamp < 0.0 {
                input_sample_r += 1.0;
                input_sample_r *= 1.2566108;
                input_sample_r = input_sample_r.clamp(0.0, 3.141527);
                input_sample_r = -f64::sin(input_sample_r) * overallscale;
                if clamp < input_sample_r {
                    clamp = input_sample_r;
                }
            }
            input_sample_r = self.last_sample_r + clamp;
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
