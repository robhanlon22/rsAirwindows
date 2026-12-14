//! XRegion · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "XRegion",
    "rsxreg",
    &[
        Parameter::new("Gain", 0.5),
        Parameter::new("First", 0.5),
        Parameter::new("Last", 0.5),
        Parameter::new("Nuke", 0.0),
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
        let &[control_gain, control_first, control_last, control_nuke, control_dry_wet] = params;
        let gain = f64::powf(f64::from(control_gain) + 0.5, 4.0);
        let high = f64::from(control_first);
        let low = f64::from(control_last);
        let mid: f64 = (high + low) * 0.5;
        let spread: f64 = 1.001 - f64::abs(high - low);
        self.biquad[0] = f64::powf(high, 3.0) * 20000.0 / sample_rate;
        if self.biquad[0] < 9e-05 {
            self.biquad[0] = 9e-05;
        }
        let compensation = f64::sqrt(self.biquad[0]) * 6.4 * spread;
        let clip_factor: f64 = 0.75 + self.biquad[0] * f64::from(control_nuke) * 37.0;
        self.biquad_a[0] = f64::powf((high + mid) * 0.5, 3.0) * 20000.0 / sample_rate;
        if self.biquad_a[0] < 9e-05 {
            self.biquad_a[0] = 9e-05;
        }
        let compensation_a = f64::sqrt(self.biquad_a[0]) * 6.4 * spread;
        let clip_factor_a: f64 = 0.75 + self.biquad_a[0] * f64::from(control_nuke) * 37.0;
        self.biquad_b[0] = f64::powf(mid, 3.0) * 20000.0 / sample_rate;
        if self.biquad_b[0] < 9e-05 {
            self.biquad_b[0] = 9e-05;
        }
        let compensation_b = f64::sqrt(self.biquad_b[0]) * 6.4 * spread;
        let clip_factor_b: f64 = 0.75 + self.biquad_b[0] * f64::from(control_nuke) * 37.0;
        self.biquad_c[0] = f64::powf((mid + low) * 0.5, 3.0) * 20000.0 / sample_rate;
        if self.biquad_c[0] < 9e-05 {
            self.biquad_c[0] = 9e-05;
        }
        let compensation_c = f64::sqrt(self.biquad_c[0]) * 6.4 * spread;
        let clip_factor_c: f64 = 0.75 + self.biquad_c[0] * f64::from(control_nuke) * 37.0;
        self.biquad_d[0] = f64::powf(low, 3.0) * 20000.0 / sample_rate;
        if self.biquad_d[0] < 9e-05 {
            self.biquad_d[0] = 9e-05;
        }
        let compensation_d = f64::sqrt(self.biquad_d[0]) * 6.4 * spread;
        let clip_factor_d: f64 = 0.75 + self.biquad_d[0] * f64::from(control_nuke) * 37.0;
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
        let [a_wet, b_wet, c_wet, d_wet] = crate::math::stage_mix(f64::from(control_nuke));
        let wet = f64::from(control_dry_wet);
        let mut out_sample: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            if gain != 1.0 {
                input_sample_l *= gain;
                input_sample_r *= gain;
            }
            let mut nuke_level_l: f64;
            let mut nuke_level_r: f64;
            input_sample_l *= clip_factor;
            input_sample_l = input_sample_l.clamp(-1.57079633, 1.57079633);
            input_sample_l = f64::sin(input_sample_l);
            out_sample = self.biquad[2] * input_sample_l + self.biquad[4] * self.biquad[8]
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
            out_sample = self.biquad[2] * input_sample_r + self.biquad[4] * self.biquad[12]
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
            input_sample_l = input_sample_l.clamp(-1.57079633, 1.57079633);
            input_sample_l = f64::sin(input_sample_l);
            input_sample_r = input_sample_r.clamp(-1.57079633, 1.57079633);
            input_sample_r = f64::sin(input_sample_r);
            if wet < 1.0 {
                input_sample_l = dry_sample_l * (1.0 - wet) + input_sample_l * wet;
                input_sample_r = dry_sample_r * (1.0 - wet) + input_sample_r * wet;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
