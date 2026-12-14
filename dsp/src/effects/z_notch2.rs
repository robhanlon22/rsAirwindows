//! ZNotch2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ZNotch2",
    "rsznou",
    &[
        Parameter::new("Input", 0.1),
        Parameter::new("Freq", 0.5),
        Parameter::new("Output", 1.0),
        Parameter::new("Poles", 0.5),
    ],
);

const BIQ_FREQ: usize = 0;
const BIQ_RESO: usize = 1;
const BIQ_A0: usize = 2;
const BIQ_A1: usize = 3;
const BIQ_A2: usize = 4;
const BIQ_B1: usize = 5;
const BIQ_B2: usize = 6;
const BIQ_A_A0: usize = 7;
const BIQ_A_A1: usize = 8;
const BIQ_A_A2: usize = 9;
const BIQ_B_A1: usize = 10;
const BIQ_B_A2: usize = 11;
const BIQ_A_B0: usize = 12;
const BIQ_A_B1: usize = 13;
const BIQ_A_B2: usize = 14;
const BIQ_B_B1: usize = 15;
const BIQ_B_B2: usize = 16;
const BIQ_S_L1: usize = 17;
const BIQ_S_L2: usize = 18;
const BIQ_S_R1: usize = 19;
const BIQ_S_R2: usize = 20;
#[derive(Debug)]
struct State {
    iir_sample_al: f64,
    iir_sample_ar: f64,
    biquad_a: [f64; 21],
    biquad_b: [f64; 21],
    biquad_c: [f64; 21],
    biquad_d: [f64; 21],
    in_trim_a: f64,
    in_trim_b: f64,
    out_trim_a: f64,
    out_trim_b: f64,
    wet_a: f64,
    wet_b: f64,
    fix_a: crate::biquad::Stereo,
    fix_b: crate::biquad::Stereo,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            iir_sample_al: 0.0,
            iir_sample_ar: 0.0,
            biquad_a: [0.0; 21],
            biquad_b: [0.0; 21],
            biquad_c: [0.0; 21],
            biquad_d: [0.0; 21],
            in_trim_a: 0.1,
            in_trim_b: 0.1,
            out_trim_a: 1.0,
            out_trim_b: 1.0,
            wet_a: 0.5,
            wet_b: 0.5,
            fix_a: Default::default(),
            fix_b: Default::default(),
            noise: crate::noise::Stereo::default(),
        }
    }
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
        let mut sample_frames = left.len() as i32;
        let in_frames_to_process: i32 = sample_frames;
        let overallscale = crate::math::scale(sample_rate);
        self.biquad_a[BIQ_FREQ] =
            f64::powf(f64::from(control_freq), 3.0) * 4700.0 / sample_rate + 0.0009963;
        let clip_factor: f64 = 0.91 - (1.0 - f64::from(control_freq)) * 0.15;
        self.biquad_a[BIQ_RESO] = 0.6180339887498949;
        self.biquad_a[BIQ_A_A0] = self.biquad_a[BIQ_A_B0];
        self.biquad_a[BIQ_A_A1] = self.biquad_a[BIQ_A_B1];
        self.biquad_a[BIQ_A_A2] = self.biquad_a[BIQ_A_B2];
        self.biquad_a[BIQ_B_A1] = self.biquad_a[BIQ_B_B1];
        self.biquad_a[BIQ_B_A2] = self.biquad_a[BIQ_B_B2];
        let mut k = f64::tan(std::f64::consts::PI * self.biquad_a[BIQ_FREQ]);
        let mut norm: f64 = 1.0 / (1.0 + k / self.biquad_a[BIQ_RESO] + k * k);
        self.biquad_a[BIQ_A_B0] = (1.0 + k * k) * norm;
        self.biquad_a[BIQ_A_B1] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_a[BIQ_A_B2] = self.biquad_a[BIQ_A_B0];
        self.biquad_a[BIQ_B_B1] = self.biquad_a[BIQ_A_B1];
        self.biquad_a[BIQ_B_B2] = (1.0 - k / self.biquad_a[BIQ_RESO] + k * k) * norm;
        self.in_trim_a = self.in_trim_b;
        self.in_trim_b = f64::from(control_input) * 10.0;
        self.in_trim_b *= self.in_trim_b;
        self.in_trim_b *= self.in_trim_b;
        self.out_trim_a = self.out_trim_b;
        self.out_trim_b = f64::from(control_output) * 10.0;
        self.wet_a = self.wet_b;
        self.wet_b = f64::powf(f64::from(control_poles), 2.0);
        let iir_amount_a: f64 = 0.00069 / overallscale;
        self.fix_b.freq = 15500.0 / sample_rate;
        self.fix_a.freq = self.fix_b.freq;
        self.fix_b.reso = 0.935;
        self.fix_a.reso = self.fix_b.reso;
        k = f64::tan(std::f64::consts::PI * self.fix_b.freq);
        norm = 1.0 / (1.0 + k / self.fix_b.reso + k * k);
        self.fix_b.a0 = k * k * norm;
        self.fix_a.a0 = self.fix_b.a0;
        self.fix_b.a1 = 2.0 * self.fix_b.a0;
        self.fix_a.a1 = self.fix_b.a1;
        self.fix_b.a2 = self.fix_b.a0;
        self.fix_a.a2 = self.fix_b.a2;
        self.fix_b.b1 = 2.0 * (k * k - 1.0) * norm;
        self.fix_a.b1 = self.fix_b.b1;
        self.fix_b.b2 = (1.0 - k / self.fix_b.reso + k * k) * norm;
        self.fix_a.b2 = self.fix_b.b2;
        let trim: f64 = 0.1 + 3.712 * self.biquad_a[BIQ_FREQ];
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            sample_frames -= 1;
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut dry_sample_l: f64;
            let mut dry_sample_r: f64;
            let overall_dry_sample_l: f64 = input_sample_l;
            let overall_dry_sample_r: f64 = input_sample_r;
            let mut out_sample: f64 = f64::from(sample_frames) / f64::from(in_frames_to_process);
            self.biquad_a[BIQ_A0] =
                self.biquad_a[BIQ_A_A0] * out_sample + self.biquad_a[BIQ_A_B0] * (1.0 - out_sample);
            self.biquad_a[BIQ_A1] =
                self.biquad_a[BIQ_A_A1] * out_sample + self.biquad_a[BIQ_A_B1] * (1.0 - out_sample);
            self.biquad_a[BIQ_A2] =
                self.biquad_a[BIQ_A_A2] * out_sample + self.biquad_a[BIQ_A_B2] * (1.0 - out_sample);
            self.biquad_a[BIQ_B1] =
                self.biquad_a[BIQ_B_A1] * out_sample + self.biquad_a[BIQ_B_B1] * (1.0 - out_sample);
            self.biquad_a[BIQ_B2] =
                self.biquad_a[BIQ_B_A2] * out_sample + self.biquad_a[BIQ_B_B2] * (1.0 - out_sample);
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
            let in_trim: f64 = self.in_trim_a * out_sample + self.in_trim_b * (1.0 - out_sample);
            let out_trim: f64 = self.out_trim_a * out_sample + self.out_trim_b * (1.0 - out_sample);
            let wet: f64 = self.wet_a * out_sample + self.wet_b * (1.0 - out_sample);
            let [a_wet, b_wet, c_wet, d_wet] = crate::math::stage_mix(wet);
            if in_trim != 1.0 {
                input_sample_l *= in_trim;
                input_sample_r *= in_trim;
            }
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            input_sample_l *= trim;
            input_sample_r *= trim;
            input_sample_l /= clip_factor;
            input_sample_r /= clip_factor;
            out_sample = input_sample_l * self.biquad_a[BIQ_A0] + self.biquad_a[BIQ_S_L1];
            out_sample = out_sample.clamp(-1.0, 1.0);
            self.biquad_a[BIQ_S_L1] = input_sample_l * self.biquad_a[BIQ_A1]
                - out_sample * self.biquad_a[BIQ_B1]
                + self.biquad_a[BIQ_S_L2];
            self.biquad_a[BIQ_S_L2] =
                input_sample_l * self.biquad_a[BIQ_A2] - out_sample * self.biquad_a[BIQ_B2];
            dry_sample_l = {
                input_sample_l = out_sample;
                input_sample_l
            };
            out_sample = input_sample_r * self.biquad_a[BIQ_A0] + self.biquad_a[BIQ_S_R1];
            out_sample = out_sample.clamp(-1.0, 1.0);
            self.biquad_a[BIQ_S_R1] = input_sample_r * self.biquad_a[BIQ_A1]
                - out_sample * self.biquad_a[BIQ_B1]
                + self.biquad_a[BIQ_S_R2];
            self.biquad_a[BIQ_S_R2] =
                input_sample_r * self.biquad_a[BIQ_A2] - out_sample * self.biquad_a[BIQ_B2];
            dry_sample_r = {
                input_sample_r = out_sample;
                input_sample_r
            };
            if b_wet > 0.0 {
                input_sample_l /= clip_factor;
                out_sample = input_sample_l * self.biquad_b[BIQ_A0] + self.biquad_b[BIQ_S_L1];
                out_sample = out_sample.clamp(-1.0, 1.0);
                self.biquad_b[BIQ_S_L1] = input_sample_l * self.biquad_b[BIQ_A1]
                    - out_sample * self.biquad_b[BIQ_B1]
                    + self.biquad_b[BIQ_S_L2];
                self.biquad_b[BIQ_S_L2] =
                    input_sample_l * self.biquad_b[BIQ_A2] - out_sample * self.biquad_b[BIQ_B2];
                dry_sample_l = {
                    input_sample_l = out_sample * b_wet + dry_sample_l * (1.0 - b_wet);
                    input_sample_l
                };
                input_sample_r /= clip_factor;
                out_sample = input_sample_r * self.biquad_b[BIQ_A0] + self.biquad_b[BIQ_S_R1];
                out_sample = out_sample.clamp(-1.0, 1.0);
                self.biquad_b[BIQ_S_R1] = input_sample_r * self.biquad_b[BIQ_A1]
                    - out_sample * self.biquad_b[BIQ_B1]
                    + self.biquad_b[BIQ_S_R2];
                self.biquad_b[BIQ_S_R2] =
                    input_sample_r * self.biquad_b[BIQ_A2] - out_sample * self.biquad_b[BIQ_B2];
                dry_sample_r = {
                    input_sample_r = out_sample * b_wet + dry_sample_r * (1.0 - b_wet);
                    input_sample_r
                };
            }
            if c_wet > 0.0 {
                input_sample_l /= clip_factor;
                out_sample = input_sample_l * self.biquad_c[BIQ_A0] + self.biquad_c[BIQ_S_L1];
                out_sample = out_sample.clamp(-1.0, 1.0);
                self.biquad_c[BIQ_S_L1] = input_sample_l * self.biquad_c[BIQ_A1]
                    - out_sample * self.biquad_c[BIQ_B1]
                    + self.biquad_c[BIQ_S_L2];
                self.biquad_c[BIQ_S_L2] =
                    input_sample_l * self.biquad_c[BIQ_A2] - out_sample * self.biquad_c[BIQ_B2];
                dry_sample_l = {
                    input_sample_l = out_sample * c_wet + dry_sample_l * (1.0 - c_wet);
                    input_sample_l
                };
                input_sample_r /= clip_factor;
                out_sample = input_sample_r * self.biquad_c[BIQ_A0] + self.biquad_c[BIQ_S_R1];
                out_sample = out_sample.clamp(-1.0, 1.0);
                self.biquad_c[BIQ_S_R1] = input_sample_r * self.biquad_c[BIQ_A1]
                    - out_sample * self.biquad_c[BIQ_B1]
                    + self.biquad_c[BIQ_S_R2];
                self.biquad_c[BIQ_S_R2] =
                    input_sample_r * self.biquad_c[BIQ_A2] - out_sample * self.biquad_c[BIQ_B2];
                dry_sample_r = {
                    input_sample_r = out_sample * c_wet + dry_sample_r * (1.0 - c_wet);
                    input_sample_r
                };
            }
            if d_wet > 0.0 {
                input_sample_l /= clip_factor;
                out_sample = input_sample_l * self.biquad_d[BIQ_A0] + self.biquad_d[BIQ_S_L1];
                out_sample = out_sample.clamp(-1.0, 1.0);
                self.biquad_d[BIQ_S_L1] = input_sample_l * self.biquad_d[BIQ_A1]
                    - out_sample * self.biquad_d[BIQ_B1]
                    + self.biquad_d[BIQ_S_L2];
                self.biquad_d[BIQ_S_L2] =
                    input_sample_l * self.biquad_d[BIQ_A2] - out_sample * self.biquad_d[BIQ_B2];
                input_sample_l = out_sample * d_wet + dry_sample_l * (1.0 - d_wet);

                input_sample_r /= clip_factor;
                out_sample = input_sample_r * self.biquad_d[BIQ_A0] + self.biquad_d[BIQ_S_R1];
                out_sample = out_sample.clamp(-1.0, 1.0);
                self.biquad_d[BIQ_S_R1] = input_sample_r * self.biquad_d[BIQ_A1]
                    - out_sample * self.biquad_d[BIQ_B1]
                    + self.biquad_d[BIQ_S_R2];
                self.biquad_d[BIQ_S_R2] =
                    input_sample_r * self.biquad_d[BIQ_A2] - out_sample * self.biquad_d[BIQ_B2];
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
            out_sample = self.fix_a.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_a.right(input_sample_r);
            input_sample_r = out_sample;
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
            out_sample = self.fix_b.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_b.right(input_sample_r);
            input_sample_r = out_sample;
            if out_trim != 1.0 {
                input_sample_l *= out_trim;
                input_sample_r *= out_trim;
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
