//! ZNotch · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ZNotch",
    "rsznot",
    &[
        Parameter::new("Input", 0.1),
        Parameter::new("Freq", 0.5),
        Parameter::new("Output", 1.0),
        Parameter::new("Poles", 0.5),
    ],
);

#[derive(Debug, Default)]
struct State {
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

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_input, control_freq, control_output, control_poles] = params;
        let overallscale = crate::math::scale(sample_rate);
        self.biquad_a[0] =
            f64::powf(f64::from(control_freq), 3.0) * 4700.0 / sample_rate + 0.0009963;
        let clip_factor: f64 = 0.91 - (1.0 - f64::from(control_freq)) * 0.15;
        self.biquad_a[1] = 0.6180339887498949;
        let mut k = f64::tan(std::f64::consts::PI * self.biquad_a[0]);
        let mut norm: f64 = 1.0 / (1.0 + k / self.biquad_a[1] + k * k);
        self.biquad_a[2] = (1.0 + k * k) * norm;
        self.biquad_a[3] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_a[4] = self.biquad_a[2];
        self.biquad_a[5] = self.biquad_a[3];
        self.biquad_a[6] = (1.0 - k / self.biquad_a[1] + k * k) * norm;
        {
            let mut x: i32 = 0;
            while x < 7 {
                self.biquad_d[x as usize] = {
                    self.biquad_c[x as usize] = {
                        self.biquad_b[x as usize] = self.biquad_a[x as usize];
                        self.biquad_b[x as usize]
                    };
                    self.biquad_c[x as usize]
                };
                x += 1;
            }
        }
        let mut in_trim = f64::from(control_input) * 10.0;
        in_trim *= in_trim;
        in_trim *= in_trim;
        let out_pad = f64::from(control_output) * 10.0;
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
        let trim: f64 = 0.1 + 3.712 * self.biquad_a[0];
        let wet = f64::powf(f64::from(control_poles), 2.0);
        let [a_wet, b_wet, c_wet, d_wet] = crate::math::stage_mix(wet);
        let mut out_sample: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut dry_sample_l: f64 = input_sample_l;
            let mut dry_sample_r: f64 = input_sample_r;
            let overall_dry_sample_l: f64 = dry_sample_l;
            let overall_dry_sample_r: f64 = dry_sample_r;
            if in_trim != 1.0 {
                input_sample_l *= in_trim;
                input_sample_r *= in_trim;
            }
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            input_sample_l *= trim;
            input_sample_r *= trim;
            input_sample_l /= clip_factor;
            out_sample = self.biquad_a[2] * input_sample_l
                + self.biquad_a[3] * self.biquad_a[7]
                + self.biquad_a[4] * self.biquad_a[8]
                - self.biquad_a[5] * self.biquad_a[9]
                - self.biquad_a[6] * self.biquad_a[10];
            self.biquad_a[8] = self.biquad_a[7];
            self.biquad_a[7] = input_sample_l;
            self.biquad_a[10] = self.biquad_a[9];
            out_sample = out_sample.clamp(-1.0, 1.0);
            dry_sample_l = {
                input_sample_l = {
                    self.biquad_a[9] = out_sample;
                    self.biquad_a[9]
                };
                input_sample_l
            };
            input_sample_r /= clip_factor;
            out_sample = self.biquad_a[2] * input_sample_r
                + self.biquad_a[3] * self.biquad_a[11]
                + self.biquad_a[4] * self.biquad_a[12]
                - self.biquad_a[5] * self.biquad_a[13]
                - self.biquad_a[6] * self.biquad_a[14];
            self.biquad_a[12] = self.biquad_a[11];
            self.biquad_a[11] = input_sample_r;
            self.biquad_a[14] = self.biquad_a[13];
            out_sample = out_sample.clamp(-1.0, 1.0);
            dry_sample_r = {
                input_sample_r = {
                    self.biquad_a[13] = out_sample;
                    self.biquad_a[13]
                };
                input_sample_r
            };
            if b_wet > 0.0 {
                input_sample_l /= clip_factor;
                out_sample = self.biquad_b[2] * input_sample_l
                    + self.biquad_b[3] * self.biquad_b[7]
                    + self.biquad_b[4] * self.biquad_b[8]
                    - self.biquad_b[5] * self.biquad_b[9]
                    - self.biquad_b[6] * self.biquad_b[10];
                self.biquad_b[8] = self.biquad_b[7];
                self.biquad_b[7] = input_sample_l;
                self.biquad_b[10] = self.biquad_b[9];
                out_sample = out_sample.clamp(-1.0, 1.0);
                self.biquad_b[9] = out_sample;
                dry_sample_l = {
                    input_sample_l = out_sample * b_wet + dry_sample_l * (1.0 - b_wet);
                    input_sample_l
                };
                input_sample_r /= clip_factor;
                out_sample = self.biquad_b[2] * input_sample_r
                    + self.biquad_b[3] * self.biquad_b[11]
                    + self.biquad_b[4] * self.biquad_b[12]
                    - self.biquad_b[5] * self.biquad_b[13]
                    - self.biquad_b[6] * self.biquad_b[14];
                self.biquad_b[12] = self.biquad_b[11];
                self.biquad_b[11] = input_sample_r;
                self.biquad_b[14] = self.biquad_b[13];
                out_sample = out_sample.clamp(-1.0, 1.0);
                self.biquad_b[13] = out_sample;
                dry_sample_r = {
                    input_sample_r = out_sample * b_wet + dry_sample_r * (1.0 - b_wet);
                    input_sample_r
                };
            }
            if c_wet > 0.0 {
                input_sample_l /= clip_factor;
                out_sample = self.biquad_c[2] * input_sample_l
                    + self.biquad_c[3] * self.biquad_c[7]
                    + self.biquad_c[4] * self.biquad_c[8]
                    - self.biquad_c[5] * self.biquad_c[9]
                    - self.biquad_c[6] * self.biquad_c[10];
                self.biquad_c[8] = self.biquad_c[7];
                self.biquad_c[7] = input_sample_l;
                self.biquad_c[10] = self.biquad_c[9];
                out_sample = out_sample.clamp(-1.0, 1.0);
                self.biquad_c[9] = out_sample;
                dry_sample_l = {
                    input_sample_l = out_sample * c_wet + dry_sample_l * (1.0 - c_wet);
                    input_sample_l
                };
                input_sample_r /= clip_factor;
                out_sample = self.biquad_c[2] * input_sample_r
                    + self.biquad_c[3] * self.biquad_c[11]
                    + self.biquad_c[4] * self.biquad_c[12]
                    - self.biquad_c[5] * self.biquad_c[13]
                    - self.biquad_c[6] * self.biquad_c[14];
                self.biquad_c[12] = self.biquad_c[11];
                self.biquad_c[11] = input_sample_r;
                self.biquad_c[14] = self.biquad_c[13];
                out_sample = out_sample.clamp(-1.0, 1.0);
                self.biquad_c[13] = out_sample;
                dry_sample_r = {
                    input_sample_r = out_sample * c_wet + dry_sample_r * (1.0 - c_wet);
                    input_sample_r
                };
            }
            if d_wet > 0.0 {
                input_sample_l /= clip_factor;
                out_sample = self.biquad_d[2] * input_sample_l
                    + self.biquad_d[3] * self.biquad_d[7]
                    + self.biquad_d[4] * self.biquad_d[8]
                    - self.biquad_d[5] * self.biquad_d[9]
                    - self.biquad_d[6] * self.biquad_d[10];
                self.biquad_d[8] = self.biquad_d[7];
                self.biquad_d[7] = input_sample_l;
                self.biquad_d[10] = self.biquad_d[9];
                out_sample = out_sample.clamp(-1.0, 1.0);
                self.biquad_d[9] = out_sample;
                input_sample_l = out_sample * d_wet + dry_sample_l * (1.0 - d_wet);

                input_sample_r /= clip_factor;
                out_sample = self.biquad_d[2] * input_sample_r
                    + self.biquad_d[3] * self.biquad_d[11]
                    + self.biquad_d[4] * self.biquad_d[12]
                    - self.biquad_d[5] * self.biquad_d[13]
                    - self.biquad_d[6] * self.biquad_d[14];
                self.biquad_d[12] = self.biquad_d[11];
                self.biquad_d[11] = input_sample_r;
                self.biquad_d[14] = self.biquad_d[13];
                out_sample = out_sample.clamp(-1.0, 1.0);
                self.biquad_d[13] = out_sample;
                input_sample_r = out_sample * d_wet + dry_sample_r * (1.0 - d_wet);
            }
            input_sample_l /= clip_factor;
            input_sample_r /= clip_factor;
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
            if out_pad != 1.0 {
                input_sample_l *= out_pad;
                input_sample_r *= out_pad;
            }
            if a_wet != 1.0 {
                input_sample_l = input_sample_l * a_wet + overall_dry_sample_l * (1.0 - a_wet);
                input_sample_r = input_sample_r * a_wet + overall_dry_sample_r * (1.0 - a_wet);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
