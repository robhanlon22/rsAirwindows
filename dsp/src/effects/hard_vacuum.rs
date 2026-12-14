//! HardVacuum · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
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
    noise: crate::noise::Stereo,
    last_sample_l: f64,
    last_sample_r: f64,
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_drive, control_warmth, control_aura, control_output, control_dry_wet] =
            params;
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
        let mut dry_sample_l: f64;
        let mut dry_sample_r: f64;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            dry_sample_l = input_sample_l;
            dry_sample_r = input_sample_r;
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
                countdown -= 1.0;
            }
            if out != 1.0 {
                input_sample_l *= out;
                input_sample_r *= out;
            }
            if wet != 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
