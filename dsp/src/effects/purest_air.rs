//! PurestAir · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PurestAir",
    "rspair",
    &[
        Parameter::new("Boost", 0.5).linear(-1.0, 1.0),
        Parameter::new("Limit", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
    last1_sample_l: f64,
    halfway_sample_l: f64,
    half_dry_sample_l: f64,
    half_diff_sample_l: f64,
    diff_sample_l: f64,
    last_sample_l: f64,
    s1_l: f64,
    s2_l: f64,
    s3_l: f64,
    apply_l: f64,
    last1_sample_r: f64,
    halfway_sample_r: f64,
    half_dry_sample_r: f64,
    half_diff_sample_r: f64,
    diff_sample_r: f64,
    last_sample_r: f64,
    s1_r: f64,
    s2_r: f64,
    s3_r: f64,
    apply_r: f64,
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
        let &[control_boost, control_limit, control_dry_wet] = params;
        let mut apply_target = f64::from(control_boost) * 2.0 - 1.0;
        let threshold = f64::powf(1.0 - f64::abs(apply_target), 3.0);
        if apply_target > 0.0 {
            apply_target *= 3.0;
        }
        let intensity = f64::powf(f64::from(control_limit), 2.0) * 5.0;
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            self.halfway_sample_l = (input_sample_l + self.last1_sample_l) / 2.0;
            self.half_dry_sample_l = self.halfway_sample_l;
            self.last1_sample_l = input_sample_l;
            self.s3_l = self.s2_l;
            self.s2_l = self.s1_l;
            self.s1_l = input_sample_l;
            let mut m1: f64 = (self.s1_l - self.s2_l) * ((self.s1_l - self.s2_l) / 1.3);
            let mut m2: f64 = (self.s2_l - self.s3_l) * ((self.s1_l - self.s2_l) / 1.3);
            let mut sense = f64::abs((m1 - m2) * ((m1 - m2) / 1.3)) * intensity;
            self.apply_l += apply_target - sense;
            self.apply_l *= 0.5;
            if self.apply_l < -1.0 {
                self.apply_l = -1.0;
            }
            let mut clamp: f64 = self.halfway_sample_l - self.half_dry_sample_l;
            if clamp > threshold {
                self.halfway_sample_l = self.last_sample_l + threshold;
            }
            if -clamp > threshold {
                self.halfway_sample_l = self.last_sample_l - threshold;
            }
            self.last_sample_l = self.halfway_sample_l;
            clamp = input_sample_l - self.last_sample_l;
            if clamp > threshold {
                input_sample_l = self.last_sample_l + threshold;
            }
            if -clamp > threshold {
                input_sample_l = self.last_sample_l - threshold;
            }
            self.last_sample_l = input_sample_l;
            self.diff_sample_l = *left_sample - input_sample_l;
            self.half_diff_sample_l = self.half_dry_sample_l - self.halfway_sample_l;
            input_sample_l =
                *left_sample + (self.diff_sample_l + self.half_diff_sample_l) * self.apply_l;
            self.halfway_sample_r = (input_sample_r + self.last1_sample_r) / 2.0;
            self.half_dry_sample_r = self.halfway_sample_r;
            self.last1_sample_r = input_sample_r;
            self.s3_r = self.s2_r;
            self.s2_r = self.s1_r;
            self.s1_r = input_sample_r;
            m1 = (self.s1_r - self.s2_r) * ((self.s1_r - self.s2_r) / 1.3);
            m2 = (self.s2_r - self.s3_r) * ((self.s1_r - self.s2_r) / 1.3);
            sense = f64::abs((m1 - m2) * ((m1 - m2) / 1.3)) * intensity;
            self.apply_r += apply_target - sense;
            self.apply_r *= 0.5;
            if self.apply_r < -1.0 {
                self.apply_r = -1.0;
            }
            clamp = self.halfway_sample_r - self.half_dry_sample_r;
            if clamp > threshold {
                self.halfway_sample_r = self.last_sample_r + threshold;
            }
            if -clamp > threshold {
                self.halfway_sample_r = self.last_sample_r - threshold;
            }
            self.last_sample_r = self.halfway_sample_r;
            clamp = input_sample_r - self.last_sample_r;
            if clamp > threshold {
                input_sample_r = self.last_sample_r + threshold;
            }
            if -clamp > threshold {
                input_sample_r = self.last_sample_r - threshold;
            }
            self.last_sample_r = input_sample_r;
            self.diff_sample_r = *right_sample - input_sample_r;
            self.half_diff_sample_r = self.half_dry_sample_r - self.halfway_sample_r;
            input_sample_r =
                *right_sample + (self.diff_sample_r + self.half_diff_sample_r) * self.apply_r;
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
