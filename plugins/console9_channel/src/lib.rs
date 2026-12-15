//! Console9Channel · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise, ramp};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Console9Channel",
    "rscn9c",
    &[Parameter::new("Pan", 0.5), Parameter::new("Fader", 0.5)],
);

#[derive(Debug)]
struct State {
    pan_a: f64,
    pan_b: f64,
    in_trim_a: f64,
    in_trim_b: f64,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            pan_a: 0.5,
            pan_b: 0.5,
            in_trim_a: 0.5,
            in_trim_b: 0.5,
            noise: noise::Stereo::default(),
        }
    }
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
        let &[control_pan, control_fader] = params;
        self.pan_a = self.pan_b;
        self.pan_b = f64::from(control_pan) * 1.57079633;
        self.in_trim_a = self.in_trim_b;
        self.in_trim_b = f64::from(control_fader) * 2.0;
        for (left_sample, right_sample, ramp) in ramp::frames(left, right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut gain_r: f64 = ramp.between(self.pan_a, self.pan_b);
            let mut gain_l: f64 = 1.57079633 - gain_r;
            gain_r = f64::sin(gain_r);
            gain_l = f64::sin(gain_l);
            let mut gain: f64 = ramp.between(self.in_trim_a, self.in_trim_b);
            if gain > 1.0 {
                gain *= gain;
            }
            if gain < 1.0 {
                gain = 1.0 - f64::powf(1.0 - gain, 2.0);
            }
            gain *= 0.763932022500211;
            input_sample_l = input_sample_l * gain_l * gain;
            input_sample_r = input_sample_r * gain_r * gain;
            input_sample_l *= 0.618033988749895;
            if input_sample_l > 1.0 {
                input_sample_l = 1.0;
            } else if input_sample_l > 0.0 {
                input_sample_l = -f64::exp_m1(f64::ln_1p(-input_sample_l) * 1.618033988749895);
            }
            if input_sample_l < -1.0 {
                input_sample_l = -1.0;
            } else if input_sample_l < 0.0 {
                input_sample_l = f64::exp_m1(f64::ln_1p(input_sample_l) * 1.618033988749895);
            }
            input_sample_r *= 0.618033988749895;
            if input_sample_r > 1.0 {
                input_sample_r = 1.0;
            } else if input_sample_r > 0.0 {
                input_sample_r = -f64::exp_m1(f64::ln_1p(-input_sample_r) * 1.618033988749895);
            }
            if input_sample_r < -1.0 {
                input_sample_r = -1.0;
            } else if input_sample_r < 0.0 {
                input_sample_r = f64::exp_m1(f64::ln_1p(input_sample_r) * 1.618033988749895);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
