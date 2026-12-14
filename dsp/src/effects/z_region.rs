//! ZRegion · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ZRegion",
    "rszreg",
    &[
        Parameter::new("Input", 0.1),
        Parameter::new("First", 0.5),
        Parameter::new("Last", 0.5),
        Parameter::new("Poles", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    biquad: [f64; 15],
    biquad_a: [f64; 15],
    biquad_b: [f64; 15],
    biquad_c: [f64; 15],
    biquad_d: [f64; 15],
    biquad_e: [f64; 15],
    biquad_f: [f64; 15],
    iir_sample_al: f64,
    iir_sample_ar: f64,
    noise: crate::noise::Stereo,
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_input, control_first, control_last, control_poles, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let high = f64::from(control_first);
        let low = f64::from(control_last);
        let mid: f64 = (high + low) * 0.5;
        let spread: f64 = 1.001 - f64::abs(high - low);
        self.biquad[0] = f64::powf(high, 3.0) * 20000.0 / sample_rate;
        if self.biquad[0] < 9e-05 {
            self.biquad[0] = 9e-05;
        }
        let compensation = f64::sqrt(self.biquad[0]) * 6.4 * spread;
        let clip_factor: f64 = 0.75 + self.biquad[0] * f64::from(control_poles) * 37.0;
        self.biquad_a[0] = f64::powf((high + mid) * 0.5, 3.0) * 20000.0 / sample_rate;
        if self.biquad_a[0] < 9e-05 {
            self.biquad_a[0] = 9e-05;
        }
        let compensation_a = f64::sqrt(self.biquad_a[0]) * 6.4 * spread;
        let clip_factor_a: f64 = 0.75 + self.biquad_a[0] * f64::from(control_poles) * 37.0;
        self.biquad_b[0] = f64::powf(mid, 3.0) * 20000.0 / sample_rate;
        if self.biquad_b[0] < 9e-05 {
            self.biquad_b[0] = 9e-05;
        }
        let compensation_b = f64::sqrt(self.biquad_b[0]) * 6.4 * spread;
        let clip_factor_b: f64 = 0.75 + self.biquad_b[0] * f64::from(control_poles) * 37.0;
        self.biquad_c[0] = f64::powf((mid + low) * 0.5, 3.0) * 20000.0 / sample_rate;
        if self.biquad_c[0] < 9e-05 {
            self.biquad_c[0] = 9e-05;
        }
        let compensation_c = f64::sqrt(self.biquad_c[0]) * 6.4 * spread;
        let clip_factor_c: f64 = 0.75 + self.biquad_c[0] * f64::from(control_poles) * 37.0;
        self.biquad_d[0] = f64::powf(low, 3.0) * 20000.0 / sample_rate;
        if self.biquad_d[0] < 9e-05 {
            self.biquad_d[0] = 9e-05;
        }
        let compensation_d = f64::sqrt(self.biquad_d[0]) * 6.4 * spread;
        let clip_factor_d: f64 = 0.75 + self.biquad_d[0] * f64::from(control_poles) * 37.0;
        let mut k = f64::tan(std::f64::consts::PI * self.biquad[0]);
        let mut norm: f64 = 1.0 / (1.0 + k / 0.7071 + k * k);
        self.biquad[2] = k / 0.7071 * norm;
        self.biquad[4] = -self.biquad[2];
        self.biquad[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad[6] = (1.0 - k / 0.7071 + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.biquad_a[0]);
        norm = 1.0 / (1.0 + k / 0.7071 + k * k);
        self.biquad_a[2] = k / 0.7071 * norm;
        self.biquad_a[4] = -self.biquad_a[2];
        self.biquad_a[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_a[6] = (1.0 - k / 0.7071 + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.biquad_b[0]);
        norm = 1.0 / (1.0 + k / 0.7071 + k * k);
        self.biquad_b[2] = k / 0.7071 * norm;
        self.biquad_b[4] = -self.biquad_b[2];
        self.biquad_b[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_b[6] = (1.0 - k / 0.7071 + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.biquad_c[0]);
        norm = 1.0 / (1.0 + k / 0.7071 + k * k);
        self.biquad_c[2] = k / 0.7071 * norm;
        self.biquad_c[4] = -self.biquad_c[2];
        self.biquad_c[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_c[6] = (1.0 - k / 0.7071 + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.biquad_d[0]);
        norm = 1.0 / (1.0 + k / 0.7071 + k * k);
        self.biquad_d[2] = k / 0.7071 * norm;
        self.biquad_d[4] = -self.biquad_d[2];
        self.biquad_d[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_d[6] = (1.0 - k / 0.7071 + k * k) * norm;
        let mut in_trim = f64::from(control_input) * 10.0;
        in_trim *= in_trim;
        in_trim *= in_trim;
        let iir_amount_a: f64 = 0.00069 / overallscale;
        self.biquad_f[0] = {
            self.biquad_e[0] = 15500.0 / sample_rate;
            self.biquad_e[0]
        };
        self.biquad_f[1] = {
            self.biquad_e[1] = 0.935;
            self.biquad_e[1]
        };
        k = f64::tan(std::f64::consts::PI * self.biquad_e[0]);
        norm = 1.0 / (1.0 + k / self.biquad_e[1] + k * k);
        self.biquad_e[2] = k * k * norm;
        self.biquad_e[3] = 2.0 * self.biquad_e[2];
        self.biquad_e[4] = self.biquad_e[2];
        self.biquad_e[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_e[6] = (1.0 - k / self.biquad_e[1] + k * k) * norm;
        for x in 0i32..7 {
            self.biquad_f[x as usize] = self.biquad_e[x as usize];
        }
        let [a_wet, b_wet, c_wet, d_wet] = crate::math::stage_mix(f64::from(control_poles));
        let wet = f64::from(control_dry_wet);
        let mut out_sample: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            let overall_dry_sample_l: f64 = dry_sample_l;
            let overall_dry_sample_r: f64 = dry_sample_r;
            if in_trim != 1.0 {
                input_sample_l *= in_trim;
                input_sample_r *= in_trim;
            }
            let mut nuke_level_l: f64;
            let mut nuke_level_r: f64;
            input_sample_l *= clip_factor;
            input_sample_l = input_sample_l.clamp(-1.57079633, 1.57079633);
            input_sample_l = f64::sin(input_sample_l);
            out_sample = self.biquad[2] * input_sample_l
                + self.biquad[3] * self.biquad[7]
                + self.biquad[4] * self.biquad[8]
                - self.biquad[5] * self.biquad[9]
                - self.biquad[6] * self.biquad[10];
            self.biquad[8] = self.biquad[7];
            self.biquad[7] = input_sample_l;
            self.biquad[10] = self.biquad[9];
            self.biquad[9] = out_sample;
            input_sample_l = out_sample / compensation;
            nuke_level_l = input_sample_l;
            input_sample_r *= clip_factor;
            input_sample_r = input_sample_r.clamp(-1.57079633, 1.57079633);
            input_sample_r = f64::sin(input_sample_r);
            out_sample = self.biquad[2] * input_sample_r
                + self.biquad[3] * self.biquad[11]
                + self.biquad[4] * self.biquad[12]
                - self.biquad[5] * self.biquad[13]
                - self.biquad[6] * self.biquad[14];
            self.biquad[12] = self.biquad[11];
            self.biquad[11] = input_sample_r;
            self.biquad[14] = self.biquad[13];
            self.biquad[13] = out_sample;
            input_sample_r = out_sample / compensation;
            nuke_level_r = input_sample_r;
            if a_wet > 0.0 {
                input_sample_l *= clip_factor_a;
                input_sample_l = input_sample_l.clamp(-1.57079633, 1.57079633);
                input_sample_l = f64::sin(input_sample_l);
                out_sample = self.biquad_a[2] * input_sample_l
                    + self.biquad_a[3] * self.biquad_a[7]
                    + self.biquad_a[4] * self.biquad_a[8]
                    - self.biquad_a[5] * self.biquad_a[9]
                    - self.biquad_a[6] * self.biquad_a[10];
                self.biquad_a[8] = self.biquad_a[7];
                self.biquad_a[7] = input_sample_l;
                self.biquad_a[10] = self.biquad_a[9];
                self.biquad_a[9] = out_sample;
                input_sample_l = out_sample / compensation_a;
                input_sample_l = input_sample_l * a_wet + nuke_level_l * (1.0 - a_wet);
                nuke_level_l = input_sample_l;
                input_sample_r *= clip_factor_a;
                input_sample_r = input_sample_r.clamp(-1.57079633, 1.57079633);
                input_sample_r = f64::sin(input_sample_r);
                out_sample = self.biquad_a[2] * input_sample_r
                    + self.biquad_a[3] * self.biquad_a[11]
                    + self.biquad_a[4] * self.biquad_a[12]
                    - self.biquad_a[5] * self.biquad_a[13]
                    - self.biquad_a[6] * self.biquad_a[14];
                self.biquad_a[12] = self.biquad_a[11];
                self.biquad_a[11] = input_sample_r;
                self.biquad_a[14] = self.biquad_a[13];
                self.biquad_a[13] = out_sample;
                input_sample_r = out_sample / compensation_a;
                input_sample_r = input_sample_r * a_wet + nuke_level_r * (1.0 - a_wet);
                nuke_level_r = input_sample_r;
            }
            if b_wet > 0.0 {
                input_sample_l *= clip_factor_b;
                input_sample_l = input_sample_l.clamp(-1.57079633, 1.57079633);
                input_sample_l = f64::sin(input_sample_l);
                out_sample = self.biquad_b[2] * input_sample_l
                    + self.biquad_b[3] * self.biquad_b[7]
                    + self.biquad_b[4] * self.biquad_b[8]
                    - self.biquad_b[5] * self.biquad_b[9]
                    - self.biquad_b[6] * self.biquad_b[10];
                self.biquad_b[8] = self.biquad_b[7];
                self.biquad_b[7] = input_sample_l;
                self.biquad_b[10] = self.biquad_b[9];
                self.biquad_b[9] = out_sample;
                input_sample_l = out_sample / compensation_b;
                input_sample_l = input_sample_l * b_wet + nuke_level_l * (1.0 - b_wet);
                nuke_level_l = input_sample_l;
                input_sample_r *= clip_factor_b;
                input_sample_r = input_sample_r.clamp(-1.57079633, 1.57079633);
                input_sample_r = f64::sin(input_sample_r);
                out_sample = self.biquad_b[2] * input_sample_r
                    + self.biquad_b[3] * self.biquad_b[11]
                    + self.biquad_b[4] * self.biquad_b[12]
                    - self.biquad_b[5] * self.biquad_b[13]
                    - self.biquad_b[6] * self.biquad_b[14];
                self.biquad_b[12] = self.biquad_b[11];
                self.biquad_b[11] = input_sample_r;
                self.biquad_b[14] = self.biquad_b[13];
                self.biquad_b[13] = out_sample;
                input_sample_r = out_sample / compensation_b;
                input_sample_r = input_sample_r * b_wet + nuke_level_r * (1.0 - b_wet);
                nuke_level_r = input_sample_r;
            }
            if c_wet > 0.0 {
                input_sample_l *= clip_factor_c;
                input_sample_l = input_sample_l.clamp(-1.57079633, 1.57079633);
                input_sample_l = f64::sin(input_sample_l);
                out_sample = self.biquad_c[2] * input_sample_l
                    + self.biquad_c[3] * self.biquad_c[7]
                    + self.biquad_c[4] * self.biquad_c[8]
                    - self.biquad_c[5] * self.biquad_c[9]
                    - self.biquad_c[6] * self.biquad_c[10];
                self.biquad_c[8] = self.biquad_c[7];
                self.biquad_c[7] = input_sample_l;
                self.biquad_c[10] = self.biquad_c[9];
                self.biquad_c[9] = out_sample;
                input_sample_l = out_sample / compensation_c;
                input_sample_l = input_sample_l * c_wet + nuke_level_l * (1.0 - c_wet);
                nuke_level_l = input_sample_l;
                input_sample_r *= clip_factor_c;
                input_sample_r = input_sample_r.clamp(-1.57079633, 1.57079633);
                input_sample_r = f64::sin(input_sample_r);
                out_sample = self.biquad_c[2] * input_sample_r
                    + self.biquad_c[3] * self.biquad_c[11]
                    + self.biquad_c[4] * self.biquad_c[12]
                    - self.biquad_c[5] * self.biquad_c[13]
                    - self.biquad_c[6] * self.biquad_c[14];
                self.biquad_c[12] = self.biquad_c[11];
                self.biquad_c[11] = input_sample_r;
                self.biquad_c[14] = self.biquad_c[13];
                self.biquad_c[13] = out_sample;
                input_sample_r = out_sample / compensation_c;
                input_sample_r = input_sample_r * c_wet + nuke_level_r * (1.0 - c_wet);
                nuke_level_r = input_sample_r;
            }
            if d_wet > 0.0 {
                input_sample_l *= clip_factor_d;
                input_sample_l = input_sample_l.clamp(-1.57079633, 1.57079633);
                input_sample_l = f64::sin(input_sample_l);
                out_sample = self.biquad_d[2] * input_sample_l
                    + self.biquad_d[3] * self.biquad_d[7]
                    + self.biquad_d[4] * self.biquad_d[8]
                    - self.biquad_d[5] * self.biquad_d[9]
                    - self.biquad_d[6] * self.biquad_d[10];
                self.biquad_d[8] = self.biquad_d[7];
                self.biquad_d[7] = input_sample_l;
                self.biquad_d[10] = self.biquad_d[9];
                self.biquad_d[9] = out_sample;
                input_sample_l = out_sample / compensation_d;
                input_sample_l = input_sample_l * d_wet + nuke_level_l * (1.0 - d_wet);
                input_sample_r *= clip_factor_d;
                input_sample_r = input_sample_r.clamp(-1.57079633, 1.57079633);
                input_sample_r = f64::sin(input_sample_r);
                out_sample = self.biquad_d[2] * input_sample_r
                    + self.biquad_d[3] * self.biquad_d[11]
                    + self.biquad_d[4] * self.biquad_d[12]
                    - self.biquad_d[5] * self.biquad_d[13]
                    - self.biquad_d[6] * self.biquad_d[14];
                self.biquad_d[12] = self.biquad_d[11];
                self.biquad_d[11] = input_sample_r;
                self.biquad_d[14] = self.biquad_d[13];
                self.biquad_d[13] = out_sample;
                input_sample_r = out_sample / compensation_d;
                input_sample_r = input_sample_r * d_wet + nuke_level_r * (1.0 - d_wet);
            }
            if f64::abs(self.iir_sample_al) < 1.18e-37 {
                self.iir_sample_al = 0.0;
            }
            self.iir_sample_al =
                self.iir_sample_al * (1.0 - iir_amount_a) + input_sample_l * iir_amount_a;
            input_sample_l -= self.iir_sample_al;
            if f64::abs(self.iir_sample_ar) < 1.18e-37 {
                self.iir_sample_ar = 0.0;
            }
            self.iir_sample_ar =
                self.iir_sample_ar * (1.0 - iir_amount_a) + input_sample_r * iir_amount_a;
            input_sample_r -= self.iir_sample_ar;
            out_sample = self.biquad_e[2] * input_sample_l
                + self.biquad_e[3] * self.biquad_e[7]
                + self.biquad_e[4] * self.biquad_e[8]
                - self.biquad_e[5] * self.biquad_e[9]
                - self.biquad_e[6] * self.biquad_e[10];
            self.biquad_e[8] = self.biquad_e[7];
            self.biquad_e[7] = input_sample_l;
            input_sample_l = out_sample;
            self.biquad_e[10] = self.biquad_e[9];
            self.biquad_e[9] = input_sample_l;
            out_sample = self.biquad_e[2] * input_sample_r
                + self.biquad_e[3] * self.biquad_e[11]
                + self.biquad_e[4] * self.biquad_e[12]
                - self.biquad_e[5] * self.biquad_e[13]
                - self.biquad_e[6] * self.biquad_e[14];
            self.biquad_e[12] = self.biquad_e[11];
            self.biquad_e[11] = input_sample_r;
            input_sample_r = out_sample;
            self.biquad_e[14] = self.biquad_e[13];
            self.biquad_e[13] = input_sample_r;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_l -= input_sample_l
                * input_sample_l
                * input_sample_l
                * input_sample_l
                * input_sample_l
                * 0.1768;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            input_sample_r -= input_sample_r
                * input_sample_r
                * input_sample_r
                * input_sample_r
                * input_sample_r
                * 0.1768;
            out_sample = self.biquad_f[2] * input_sample_l
                + self.biquad_f[3] * self.biquad_f[7]
                + self.biquad_f[4] * self.biquad_f[8]
                - self.biquad_f[5] * self.biquad_f[9]
                - self.biquad_f[6] * self.biquad_f[10];
            self.biquad_f[8] = self.biquad_f[7];
            self.biquad_f[7] = input_sample_l;
            input_sample_l = out_sample;
            self.biquad_f[10] = self.biquad_f[9];
            self.biquad_f[9] = input_sample_l;
            out_sample = self.biquad_f[2] * input_sample_r
                + self.biquad_f[3] * self.biquad_f[11]
                + self.biquad_f[4] * self.biquad_f[12]
                - self.biquad_f[5] * self.biquad_f[13]
                - self.biquad_f[6] * self.biquad_f[14];
            self.biquad_f[12] = self.biquad_f[11];
            self.biquad_f[11] = input_sample_r;
            input_sample_r = out_sample;
            self.biquad_f[14] = self.biquad_f[13];
            self.biquad_f[13] = input_sample_r;
            if wet != 1.0 {
                input_sample_l = input_sample_l * wet + overall_dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + overall_dry_sample_r * (1.0 - wet);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
