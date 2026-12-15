//! HardVacuum · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "HardVacuum",
    "rshrdv",
    &[
        Parameter::new("Drive", 0.0).linear(0.0, 2.0),
        Parameter::new("Warmth", 0.0),
        Parameter::new("Aura", 0.0),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
    last_sample_l: f64,
    last_sample_r: f64,
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[
            control_drive,
            control_warmth,
            control_aura,
            control_output,
            control_dry_wet,
        ] = params;
        let mut multistage = f64::from(control_drive) * 2.0;
        if multistage > 1.0 {
            multistage *= multistage;
        }
        let mut countdown: f64;
        let mut warmth = f64::from(control_warmth);
        let invwarmth: f64 = 1.0 - warmth;
        warmth /= 1.57079633;
        let aura = f64::from(control_aura) * 3.1415926;
        let out = f64::from(control_output);
        let wet = f64::from(control_dry_wet);
        let mut drive: f64;
        let mut positive: f64;
        let mut negative: f64;
        let mut bridgerectifier_l: f64;
        let mut bridgerectifier_r: f64;
        let mut skew_l: f64;
        let mut skew_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*left_sample, *right_sample);
            let [mut input_sample_l, mut input_sample_r] = dry;
            skew_l = input_sample_l - self.last_sample_l;
            skew_r = input_sample_r - self.last_sample_r;
            self.last_sample_l = input_sample_l;
            self.last_sample_r = input_sample_r;
            bridgerectifier_l = f64::abs(skew_l);
            bridgerectifier_r = f64::abs(skew_r);
            if bridgerectifier_l > 3.1415926 {
                bridgerectifier_l = 3.1415926;
            }
            if bridgerectifier_r > 3.1415926 {
                bridgerectifier_r = 3.1415926;
            }
            bridgerectifier_l = f64::sin(bridgerectifier_l);
            bridgerectifier_r = f64::sin(bridgerectifier_r);
            if skew_l > 0.0 {
                skew_l = bridgerectifier_l * aura;
            } else {
                skew_l = -bridgerectifier_l * aura;
            }
            if skew_r > 0.0 {
                skew_r = bridgerectifier_r * aura;
            } else {
                skew_r = -bridgerectifier_r * aura;
            }
            skew_l *= input_sample_l;
            skew_r *= input_sample_r;
            skew_l *= 1.557079633;
            skew_r *= 1.557079633;
            countdown = multistage;
            while countdown > 0.0 {
                if countdown > 1.0 {
                    drive = 1.557079633;
                } else {
                    drive = countdown * (1.0 + 0.557079633 * invwarmth);
                }
                positive = drive - warmth;
                negative = drive + warmth;
                bridgerectifier_l = f64::abs(input_sample_l);
                bridgerectifier_r = f64::abs(input_sample_r);
                bridgerectifier_l += skew_l;
                bridgerectifier_r += skew_r;
                if bridgerectifier_l > 1.57079633 {
                    bridgerectifier_l = 1.57079633;
                }
                if bridgerectifier_r > 1.57079633 {
                    bridgerectifier_r = 1.57079633;
                }
                bridgerectifier_l = f64::sin(bridgerectifier_l);
                bridgerectifier_r = f64::sin(bridgerectifier_r);
                bridgerectifier_l *= drive;
                bridgerectifier_r *= drive;
                bridgerectifier_l += skew_l;
                bridgerectifier_r += skew_r;
                if bridgerectifier_l > 1.57079633 {
                    bridgerectifier_l = 1.57079633;
                }
                if bridgerectifier_r > 1.57079633 {
                    bridgerectifier_r = 1.57079633;
                }
                bridgerectifier_l = f64::sin(bridgerectifier_l);
                bridgerectifier_r = f64::sin(bridgerectifier_r);
                if input_sample_l > 0.0 {
                    input_sample_l = input_sample_l * (1.0 - positive + skew_l)
                        + bridgerectifier_l * (positive + skew_l);
                } else {
                    input_sample_l = input_sample_l * (1.0 - negative + skew_l)
                        - bridgerectifier_l * (negative + skew_l);
                }
                if input_sample_r > 0.0 {
                    input_sample_r = input_sample_r * (1.0 - positive + skew_r)
                        + bridgerectifier_r * (positive + skew_r);
                } else {
                    input_sample_r = input_sample_r * (1.0 - negative + skew_r)
                        - bridgerectifier_r * (negative + skew_r);
                }
                // Aura adds a slew term to both mix weights. At high drive
                // it can multiply the previous stage's peak four times.
                // Bound only the wet cascade, leaving the dry path intact.
                input_sample_l = input_sample_l.clamp(-16.0, 16.0);
                input_sample_r = input_sample_r.clamp(-16.0, 16.0);
                countdown -= 1.0;
            }
            if out != 1.0 {
                input_sample_l *= out;
                input_sample_r *= out;
            }
            let mixed = math::mix(dry, [input_sample_l, input_sample_r], wet);
            [*left_sample, *right_sample] = self.noise.output(mixed, precision);
        }
    }
}
