//! Trianglizer · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Trianglizer",
    "rstria",
    &[
        Parameter::new("Tri/Fat", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_tri_fat, control_dry_wet] = params;
        let offset = (f64::from(control_tri_fat) + 1.0) * 0.5;
        let inverter: f64 = offset * 2.0 - 1.0;
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*left_sample, *right_sample);
            let [mut input_sample_l, mut input_sample_r] = dry;
            if input_sample_l > 1.0 {
                input_sample_l = 1.0;
            } else if input_sample_l > 0.0 {
                input_sample_l = -f64::exp_m1(
                    f64::ln_1p(-input_sample_l) * (offset + input_sample_l * inverter),
                );
            }
            if input_sample_l < -1.0 {
                input_sample_l = -1.0;
            } else if input_sample_l < 0.0 {
                input_sample_l =
                    f64::exp_m1(f64::ln_1p(input_sample_l) * (offset - input_sample_l * inverter));
            }
            if input_sample_r > 1.0 {
                input_sample_r = 1.0;
            } else if input_sample_r > 0.0 {
                input_sample_r = -f64::exp_m1(
                    f64::ln_1p(-input_sample_r) * (offset + input_sample_r * inverter),
                );
            }
            if input_sample_r < -1.0 {
                input_sample_r = -1.0;
            } else if input_sample_r < 0.0 {
                input_sample_r =
                    f64::exp_m1(f64::ln_1p(input_sample_r) * (offset - input_sample_r * inverter));
            }
            let mixed = math::mix(dry, [input_sample_l, input_sample_r], wet);
            [*left_sample, *right_sample] = self.noise.output(mixed, precision);
        }
    }
}
