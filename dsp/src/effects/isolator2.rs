//! Isolator2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Isolator2",
    "rsisom",
    &[
        Parameter::new("Freq", 1.0),
        Parameter::new("Reso", 0.0),
        Parameter::new("High", 0.0),
        Parameter::new("Low", 1.0),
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
    biquad_a: [f64; 21],
    biquad_b: [f64; 21],
    biquad_c: [f64; 21],
    biquad_d: [f64; 21],
    biquad_e: [f64; 21],
    biquad_f: [f64; 21],
    biquad_g: [f64; 21],
    high_a: f64,
    high_b: f64,
    low_a: f64,
    low_b: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            biquad_a: [0.0; 21],
            biquad_b: [0.0; 21],
            biquad_c: [0.0; 21],
            biquad_d: [0.0; 21],
            biquad_e: [0.0; 21],
            biquad_f: [0.0; 21],
            biquad_g: [0.0; 21],
            high_a: 0.0,
            high_b: 0.0,
            low_a: 1.0,
            low_b: 1.0,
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
        let &[control_freq, control_reso, control_high, control_low] = params;
        let mut sample_frames = left.len() as i32;
        let in_frames_to_process: i32 = sample_frames;
        let overallscale = crate::math::scale(sample_rate);
        self.biquad_a[BIQ_FREQ] =
            f64::powf(f64::from(control_freq), 2.0 * f64::sqrt(overallscale)) * 0.4999;
        if self.biquad_a[BIQ_FREQ] < 0.0005 {
            self.biquad_a[BIQ_FREQ] = 0.0005;
        }
        self.biquad_g[BIQ_FREQ] = {
            self.biquad_f[BIQ_FREQ] = {
                self.biquad_e[BIQ_FREQ] = {
                    self.biquad_d[BIQ_FREQ] = {
                        self.biquad_c[BIQ_FREQ] = {
                            self.biquad_b[BIQ_FREQ] = self.biquad_a[BIQ_FREQ];
                            self.biquad_b[BIQ_FREQ]
                        };
                        self.biquad_c[BIQ_FREQ]
                    };
                    self.biquad_d[BIQ_FREQ]
                };
                self.biquad_e[BIQ_FREQ]
            };
            self.biquad_f[BIQ_FREQ]
        };
        let mut reso = f64::powf(f64::from(control_reso), 2.0);
        let reso_boost: f64 = reso + 1.0;
        reso = 1.0 - reso;
        self.biquad_a[BIQ_RESO] = 4.46570214 * reso_boost;
        self.biquad_b[BIQ_RESO] = 1.51387132 * reso_boost;
        self.biquad_c[BIQ_RESO] = 0.93979296 * reso_boost;
        self.biquad_d[BIQ_RESO] = 0.70710678 * reso_boost;
        self.biquad_e[BIQ_RESO] = 0.59051105 * reso_boost;
        self.biquad_f[BIQ_RESO] = 0.52972649 * reso_boost;
        self.biquad_g[BIQ_RESO] = 0.50316379 * reso_boost;
        self.biquad_a[BIQ_A_A0] = self.biquad_a[BIQ_A_B0];
        self.biquad_a[BIQ_A_A1] = self.biquad_a[BIQ_A_B1];
        self.biquad_a[BIQ_A_A2] = self.biquad_a[BIQ_A_B2];
        self.biquad_a[BIQ_B_A1] = self.biquad_a[BIQ_B_B1];
        self.biquad_a[BIQ_B_A2] = self.biquad_a[BIQ_B_B2];
        self.biquad_b[BIQ_A_A0] = self.biquad_b[BIQ_A_B0];
        self.biquad_b[BIQ_A_A1] = self.biquad_b[BIQ_A_B1];
        self.biquad_b[BIQ_A_A2] = self.biquad_b[BIQ_A_B2];
        self.biquad_b[BIQ_B_A1] = self.biquad_b[BIQ_B_B1];
        self.biquad_b[BIQ_B_A2] = self.biquad_b[BIQ_B_B2];
        self.biquad_c[BIQ_A_A0] = self.biquad_c[BIQ_A_B0];
        self.biquad_c[BIQ_A_A1] = self.biquad_c[BIQ_A_B1];
        self.biquad_c[BIQ_A_A2] = self.biquad_c[BIQ_A_B2];
        self.biquad_c[BIQ_B_A1] = self.biquad_c[BIQ_B_B1];
        self.biquad_c[BIQ_B_A2] = self.biquad_c[BIQ_B_B2];
        self.biquad_d[BIQ_A_A0] = self.biquad_d[BIQ_A_B0];
        self.biquad_d[BIQ_A_A1] = self.biquad_d[BIQ_A_B1];
        self.biquad_d[BIQ_A_A2] = self.biquad_d[BIQ_A_B2];
        self.biquad_d[BIQ_B_A1] = self.biquad_d[BIQ_B_B1];
        self.biquad_d[BIQ_B_A2] = self.biquad_d[BIQ_B_B2];
        self.biquad_e[BIQ_A_A0] = self.biquad_e[BIQ_A_B0];
        self.biquad_e[BIQ_A_A1] = self.biquad_e[BIQ_A_B1];
        self.biquad_e[BIQ_A_A2] = self.biquad_e[BIQ_A_B2];
        self.biquad_e[BIQ_B_A1] = self.biquad_e[BIQ_B_B1];
        self.biquad_e[BIQ_B_A2] = self.biquad_e[BIQ_B_B2];
        self.biquad_f[BIQ_A_A0] = self.biquad_f[BIQ_A_B0];
        self.biquad_f[BIQ_A_A1] = self.biquad_f[BIQ_A_B1];
        self.biquad_f[BIQ_A_A2] = self.biquad_f[BIQ_A_B2];
        self.biquad_f[BIQ_B_A1] = self.biquad_f[BIQ_B_B1];
        self.biquad_f[BIQ_B_A2] = self.biquad_f[BIQ_B_B2];
        self.biquad_g[BIQ_A_A0] = self.biquad_g[BIQ_A_B0];
        self.biquad_g[BIQ_A_A1] = self.biquad_g[BIQ_A_B1];
        self.biquad_g[BIQ_A_A2] = self.biquad_g[BIQ_A_B2];
        self.biquad_g[BIQ_B_A1] = self.biquad_g[BIQ_B_B1];
        self.biquad_g[BIQ_B_A2] = self.biquad_g[BIQ_B_B2];
        let mut k = f64::tan(std::f64::consts::PI * self.biquad_a[BIQ_FREQ]);
        let mut norm: f64 = 1.0 / (1.0 + k / self.biquad_a[BIQ_RESO] + k * k);
        self.biquad_a[BIQ_A_B0] = k * k * norm;
        self.biquad_a[BIQ_A_B1] = 2.0 * self.biquad_a[BIQ_A_B0];
        self.biquad_a[BIQ_A_B2] = self.biquad_a[BIQ_A_B0];
        self.biquad_a[BIQ_B_B1] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_a[BIQ_B_B2] = (1.0 - k / self.biquad_a[BIQ_RESO] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.biquad_b[BIQ_FREQ]);
        norm = 1.0 / (1.0 + k / self.biquad_b[BIQ_RESO] + k * k);
        self.biquad_b[BIQ_A_B0] = k * k * norm;
        self.biquad_b[BIQ_A_B1] = 2.0 * self.biquad_b[BIQ_A_B0];
        self.biquad_b[BIQ_A_B2] = self.biquad_b[BIQ_A_B0];
        self.biquad_b[BIQ_B_B1] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_b[BIQ_B_B2] = (1.0 - k / self.biquad_b[BIQ_RESO] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.biquad_c[BIQ_FREQ]);
        norm = 1.0 / (1.0 + k / self.biquad_c[BIQ_RESO] + k * k);
        self.biquad_c[BIQ_A_B0] = k * k * norm;
        self.biquad_c[BIQ_A_B1] = 2.0 * self.biquad_c[BIQ_A_B0];
        self.biquad_c[BIQ_A_B2] = self.biquad_c[BIQ_A_B0];
        self.biquad_c[BIQ_B_B1] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_c[BIQ_B_B2] = (1.0 - k / self.biquad_c[BIQ_RESO] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.biquad_d[BIQ_FREQ]);
        norm = 1.0 / (1.0 + k / self.biquad_d[BIQ_RESO] + k * k);
        self.biquad_d[BIQ_A_B0] = k * k * norm;
        self.biquad_d[BIQ_A_B1] = 2.0 * self.biquad_d[BIQ_A_B0];
        self.biquad_d[BIQ_A_B2] = self.biquad_d[BIQ_A_B0];
        self.biquad_d[BIQ_B_B1] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_d[BIQ_B_B2] = (1.0 - k / self.biquad_d[BIQ_RESO] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.biquad_e[BIQ_FREQ]);
        norm = 1.0 / (1.0 + k / self.biquad_e[BIQ_RESO] + k * k);
        self.biquad_e[BIQ_A_B0] = k * k * norm;
        self.biquad_e[BIQ_A_B1] = 2.0 * self.biquad_e[BIQ_A_B0];
        self.biquad_e[BIQ_A_B2] = self.biquad_e[BIQ_A_B0];
        self.biquad_e[BIQ_B_B1] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_e[BIQ_B_B2] = (1.0 - k / self.biquad_e[BIQ_RESO] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.biquad_f[BIQ_FREQ]);
        norm = 1.0 / (1.0 + k / self.biquad_f[BIQ_RESO] + k * k);
        self.biquad_f[BIQ_A_B0] = k * k * norm;
        self.biquad_f[BIQ_A_B1] = 2.0 * self.biquad_f[BIQ_A_B0];
        self.biquad_f[BIQ_A_B2] = self.biquad_f[BIQ_A_B0];
        self.biquad_f[BIQ_B_B1] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_f[BIQ_B_B2] = (1.0 - k / self.biquad_f[BIQ_RESO] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.biquad_g[BIQ_FREQ]);
        norm = 1.0 / (1.0 + k / self.biquad_g[BIQ_RESO] + k * k);
        self.biquad_g[BIQ_A_B0] = k * k * norm;
        self.biquad_g[BIQ_A_B1] = 2.0 * self.biquad_g[BIQ_A_B0];
        self.biquad_g[BIQ_A_B2] = self.biquad_g[BIQ_A_B0];
        self.biquad_g[BIQ_B_B1] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_g[BIQ_B_B2] = (1.0 - k / self.biquad_g[BIQ_RESO] + k * k) * norm;
        let mut bypass: bool = f64::from(control_freq) == 1.0;
        self.high_a = self.high_b;
        self.high_b = f64::from(control_high) * reso;
        if self.high_b > 0.0 {
            bypass = false;
        }
        self.low_a = self.low_b;
        self.low_b = f64::from(control_low) * reso;
        if self.low_b < 1.0 {
            bypass = false;
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            sample_frames -= 1;
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            let temp: f64 = f64::from(sample_frames) / f64::from(in_frames_to_process);
            self.biquad_a[BIQ_A0] =
                self.biquad_a[BIQ_A_A0] * temp + self.biquad_a[BIQ_A_B0] * (1.0 - temp);
            self.biquad_a[BIQ_A1] =
                self.biquad_a[BIQ_A_A1] * temp + self.biquad_a[BIQ_A_B1] * (1.0 - temp);
            self.biquad_a[BIQ_A2] =
                self.biquad_a[BIQ_A_A2] * temp + self.biquad_a[BIQ_A_B2] * (1.0 - temp);
            self.biquad_a[BIQ_B1] =
                self.biquad_a[BIQ_B_A1] * temp + self.biquad_a[BIQ_B_B1] * (1.0 - temp);
            self.biquad_a[BIQ_B2] =
                self.biquad_a[BIQ_B_A2] * temp + self.biquad_a[BIQ_B_B2] * (1.0 - temp);
            self.biquad_b[BIQ_A0] =
                self.biquad_b[BIQ_A_A0] * temp + self.biquad_b[BIQ_A_B0] * (1.0 - temp);
            self.biquad_b[BIQ_A1] =
                self.biquad_b[BIQ_A_A1] * temp + self.biquad_b[BIQ_A_B1] * (1.0 - temp);
            self.biquad_b[BIQ_A2] =
                self.biquad_b[BIQ_A_A2] * temp + self.biquad_b[BIQ_A_B2] * (1.0 - temp);
            self.biquad_b[BIQ_B1] =
                self.biquad_b[BIQ_B_A1] * temp + self.biquad_b[BIQ_B_B1] * (1.0 - temp);
            self.biquad_b[BIQ_B2] =
                self.biquad_b[BIQ_B_A2] * temp + self.biquad_b[BIQ_B_B2] * (1.0 - temp);
            self.biquad_c[BIQ_A0] =
                self.biquad_c[BIQ_A_A0] * temp + self.biquad_c[BIQ_A_B0] * (1.0 - temp);
            self.biquad_c[BIQ_A1] =
                self.biquad_c[BIQ_A_A1] * temp + self.biquad_c[BIQ_A_B1] * (1.0 - temp);
            self.biquad_c[BIQ_A2] =
                self.biquad_c[BIQ_A_A2] * temp + self.biquad_c[BIQ_A_B2] * (1.0 - temp);
            self.biquad_c[BIQ_B1] =
                self.biquad_c[BIQ_B_A1] * temp + self.biquad_c[BIQ_B_B1] * (1.0 - temp);
            self.biquad_c[BIQ_B2] =
                self.biquad_c[BIQ_B_A2] * temp + self.biquad_c[BIQ_B_B2] * (1.0 - temp);
            self.biquad_d[BIQ_A0] =
                self.biquad_d[BIQ_A_A0] * temp + self.biquad_d[BIQ_A_B0] * (1.0 - temp);
            self.biquad_d[BIQ_A1] =
                self.biquad_d[BIQ_A_A1] * temp + self.biquad_d[BIQ_A_B1] * (1.0 - temp);
            self.biquad_d[BIQ_A2] =
                self.biquad_d[BIQ_A_A2] * temp + self.biquad_d[BIQ_A_B2] * (1.0 - temp);
            self.biquad_d[BIQ_B1] =
                self.biquad_d[BIQ_B_A1] * temp + self.biquad_d[BIQ_B_B1] * (1.0 - temp);
            self.biquad_d[BIQ_B2] =
                self.biquad_d[BIQ_B_A2] * temp + self.biquad_d[BIQ_B_B2] * (1.0 - temp);
            self.biquad_e[BIQ_A0] =
                self.biquad_e[BIQ_A_A0] * temp + self.biquad_e[BIQ_A_B0] * (1.0 - temp);
            self.biquad_e[BIQ_A1] =
                self.biquad_e[BIQ_A_A1] * temp + self.biquad_e[BIQ_A_B1] * (1.0 - temp);
            self.biquad_e[BIQ_A2] =
                self.biquad_e[BIQ_A_A2] * temp + self.biquad_e[BIQ_A_B2] * (1.0 - temp);
            self.biquad_e[BIQ_B1] =
                self.biquad_e[BIQ_B_A1] * temp + self.biquad_e[BIQ_B_B1] * (1.0 - temp);
            self.biquad_e[BIQ_B2] =
                self.biquad_e[BIQ_B_A2] * temp + self.biquad_e[BIQ_B_B2] * (1.0 - temp);
            self.biquad_f[BIQ_A0] =
                self.biquad_f[BIQ_A_A0] * temp + self.biquad_f[BIQ_A_B0] * (1.0 - temp);
            self.biquad_f[BIQ_A1] =
                self.biquad_f[BIQ_A_A1] * temp + self.biquad_f[BIQ_A_B1] * (1.0 - temp);
            self.biquad_f[BIQ_A2] =
                self.biquad_f[BIQ_A_A2] * temp + self.biquad_f[BIQ_A_B2] * (1.0 - temp);
            self.biquad_f[BIQ_B1] =
                self.biquad_f[BIQ_B_A1] * temp + self.biquad_f[BIQ_B_B1] * (1.0 - temp);
            self.biquad_f[BIQ_B2] =
                self.biquad_f[BIQ_B_A2] * temp + self.biquad_f[BIQ_B_B2] * (1.0 - temp);
            self.biquad_g[BIQ_A0] =
                self.biquad_g[BIQ_A_A0] * temp + self.biquad_g[BIQ_A_B0] * (1.0 - temp);
            self.biquad_g[BIQ_A1] =
                self.biquad_g[BIQ_A_A1] * temp + self.biquad_g[BIQ_A_B1] * (1.0 - temp);
            self.biquad_g[BIQ_A2] =
                self.biquad_g[BIQ_A_A2] * temp + self.biquad_g[BIQ_A_B2] * (1.0 - temp);
            self.biquad_g[BIQ_B1] =
                self.biquad_g[BIQ_B_A1] * temp + self.biquad_g[BIQ_B_B1] * (1.0 - temp);
            self.biquad_g[BIQ_B2] =
                self.biquad_g[BIQ_B_A2] * temp + self.biquad_g[BIQ_B_B2] * (1.0 - temp);
            let high: f64 = self.high_a * temp + self.high_b * (1.0 - temp);
            let low: f64 = self.low_a * temp + self.low_b * (1.0 - temp);
            let mut out_sample: f64 =
                input_sample_l * self.biquad_a[BIQ_A0] + self.biquad_a[BIQ_S_L1];
            self.biquad_a[BIQ_S_L1] = input_sample_l * self.biquad_a[BIQ_A1]
                - out_sample * self.biquad_a[BIQ_B1]
                + self.biquad_a[BIQ_S_L2];
            self.biquad_a[BIQ_S_L2] =
                input_sample_l * self.biquad_a[BIQ_A2] - out_sample * self.biquad_a[BIQ_B2];
            crate::biquad::bound_history::<256>(&mut self.biquad_a, BIQ_S_L1);
            input_sample_l = out_sample;
            out_sample = input_sample_r * self.biquad_a[BIQ_A0] + self.biquad_a[BIQ_S_R1];
            self.biquad_a[BIQ_S_R1] = input_sample_r * self.biquad_a[BIQ_A1]
                - out_sample * self.biquad_a[BIQ_B1]
                + self.biquad_a[BIQ_S_R2];
            self.biquad_a[BIQ_S_R2] =
                input_sample_r * self.biquad_a[BIQ_A2] - out_sample * self.biquad_a[BIQ_B2];
            crate::biquad::bound_history::<256>(&mut self.biquad_a, BIQ_S_R1);
            input_sample_r = out_sample;
            out_sample = input_sample_l * self.biquad_b[BIQ_A0] + self.biquad_b[BIQ_S_L1];
            self.biquad_b[BIQ_S_L1] = input_sample_l * self.biquad_b[BIQ_A1]
                - out_sample * self.biquad_b[BIQ_B1]
                + self.biquad_b[BIQ_S_L2];
            self.biquad_b[BIQ_S_L2] =
                input_sample_l * self.biquad_b[BIQ_A2] - out_sample * self.biquad_b[BIQ_B2];
            crate::biquad::bound_history::<256>(&mut self.biquad_b, BIQ_S_L1);
            input_sample_l = out_sample;
            out_sample = input_sample_r * self.biquad_b[BIQ_A0] + self.biquad_b[BIQ_S_R1];
            self.biquad_b[BIQ_S_R1] = input_sample_r * self.biquad_b[BIQ_A1]
                - out_sample * self.biquad_b[BIQ_B1]
                + self.biquad_b[BIQ_S_R2];
            self.biquad_b[BIQ_S_R2] =
                input_sample_r * self.biquad_b[BIQ_A2] - out_sample * self.biquad_b[BIQ_B2];
            crate::biquad::bound_history::<256>(&mut self.biquad_b, BIQ_S_R1);
            input_sample_r = out_sample;
            out_sample = input_sample_l * self.biquad_c[BIQ_A0] + self.biquad_c[BIQ_S_L1];
            self.biquad_c[BIQ_S_L1] = input_sample_l * self.biquad_c[BIQ_A1]
                - out_sample * self.biquad_c[BIQ_B1]
                + self.biquad_c[BIQ_S_L2];
            self.biquad_c[BIQ_S_L2] =
                input_sample_l * self.biquad_c[BIQ_A2] - out_sample * self.biquad_c[BIQ_B2];
            crate::biquad::bound_history::<256>(&mut self.biquad_c, BIQ_S_L1);
            input_sample_l = out_sample;
            out_sample = input_sample_r * self.biquad_c[BIQ_A0] + self.biquad_c[BIQ_S_R1];
            self.biquad_c[BIQ_S_R1] = input_sample_r * self.biquad_c[BIQ_A1]
                - out_sample * self.biquad_c[BIQ_B1]
                + self.biquad_c[BIQ_S_R2];
            self.biquad_c[BIQ_S_R2] =
                input_sample_r * self.biquad_c[BIQ_A2] - out_sample * self.biquad_c[BIQ_B2];
            crate::biquad::bound_history::<256>(&mut self.biquad_c, BIQ_S_R1);
            input_sample_r = out_sample;
            out_sample = input_sample_l * self.biquad_d[BIQ_A0] + self.biquad_d[BIQ_S_L1];
            self.biquad_d[BIQ_S_L1] = input_sample_l * self.biquad_d[BIQ_A1]
                - out_sample * self.biquad_d[BIQ_B1]
                + self.biquad_d[BIQ_S_L2];
            self.biquad_d[BIQ_S_L2] =
                input_sample_l * self.biquad_d[BIQ_A2] - out_sample * self.biquad_d[BIQ_B2];
            crate::biquad::bound_history::<256>(&mut self.biquad_d, BIQ_S_L1);
            input_sample_l = out_sample;
            out_sample = input_sample_r * self.biquad_d[BIQ_A0] + self.biquad_d[BIQ_S_R1];
            self.biquad_d[BIQ_S_R1] = input_sample_r * self.biquad_d[BIQ_A1]
                - out_sample * self.biquad_d[BIQ_B1]
                + self.biquad_d[BIQ_S_R2];
            self.biquad_d[BIQ_S_R2] =
                input_sample_r * self.biquad_d[BIQ_A2] - out_sample * self.biquad_d[BIQ_B2];
            crate::biquad::bound_history::<256>(&mut self.biquad_d, BIQ_S_R1);
            input_sample_r = out_sample;
            out_sample = input_sample_l * self.biquad_e[BIQ_A0] + self.biquad_e[BIQ_S_L1];
            self.biquad_e[BIQ_S_L1] = input_sample_l * self.biquad_e[BIQ_A1]
                - out_sample * self.biquad_e[BIQ_B1]
                + self.biquad_e[BIQ_S_L2];
            self.biquad_e[BIQ_S_L2] =
                input_sample_l * self.biquad_e[BIQ_A2] - out_sample * self.biquad_e[BIQ_B2];
            crate::biquad::bound_history::<256>(&mut self.biquad_e, BIQ_S_L1);
            input_sample_l = out_sample;
            out_sample = input_sample_r * self.biquad_e[BIQ_A0] + self.biquad_e[BIQ_S_R1];
            self.biquad_e[BIQ_S_R1] = input_sample_r * self.biquad_e[BIQ_A1]
                - out_sample * self.biquad_e[BIQ_B1]
                + self.biquad_e[BIQ_S_R2];
            self.biquad_e[BIQ_S_R2] =
                input_sample_r * self.biquad_e[BIQ_A2] - out_sample * self.biquad_e[BIQ_B2];
            crate::biquad::bound_history::<256>(&mut self.biquad_e, BIQ_S_R1);
            input_sample_r = out_sample;
            out_sample = input_sample_l * self.biquad_f[BIQ_A0] + self.biquad_f[BIQ_S_L1];
            self.biquad_f[BIQ_S_L1] = input_sample_l * self.biquad_f[BIQ_A1]
                - out_sample * self.biquad_f[BIQ_B1]
                + self.biquad_f[BIQ_S_L2];
            self.biquad_f[BIQ_S_L2] =
                input_sample_l * self.biquad_f[BIQ_A2] - out_sample * self.biquad_f[BIQ_B2];
            crate::biquad::bound_history::<256>(&mut self.biquad_f, BIQ_S_L1);
            input_sample_l = out_sample;
            out_sample = input_sample_r * self.biquad_f[BIQ_A0] + self.biquad_f[BIQ_S_R1];
            self.biquad_f[BIQ_S_R1] = input_sample_r * self.biquad_f[BIQ_A1]
                - out_sample * self.biquad_f[BIQ_B1]
                + self.biquad_f[BIQ_S_R2];
            self.biquad_f[BIQ_S_R2] =
                input_sample_r * self.biquad_f[BIQ_A2] - out_sample * self.biquad_f[BIQ_B2];
            crate::biquad::bound_history::<256>(&mut self.biquad_f, BIQ_S_R1);
            input_sample_r = out_sample;
            out_sample = input_sample_l * self.biquad_g[BIQ_A0] + self.biquad_g[BIQ_S_L1];
            self.biquad_g[BIQ_S_L1] = input_sample_l * self.biquad_g[BIQ_A1]
                - out_sample * self.biquad_g[BIQ_B1]
                + self.biquad_g[BIQ_S_L2];
            self.biquad_g[BIQ_S_L2] =
                input_sample_l * self.biquad_g[BIQ_A2] - out_sample * self.biquad_g[BIQ_B2];
            crate::biquad::bound_history::<256>(&mut self.biquad_g, BIQ_S_L1);
            input_sample_l = out_sample;
            out_sample = input_sample_r * self.biquad_g[BIQ_A0] + self.biquad_g[BIQ_S_R1];
            self.biquad_g[BIQ_S_R1] = input_sample_r * self.biquad_g[BIQ_A1]
                - out_sample * self.biquad_g[BIQ_B1]
                + self.biquad_g[BIQ_S_R2];
            self.biquad_g[BIQ_S_R2] =
                input_sample_r * self.biquad_g[BIQ_A2] - out_sample * self.biquad_g[BIQ_B2];
            crate::biquad::bound_history::<256>(&mut self.biquad_g, BIQ_S_R1);
            input_sample_r = out_sample;
            if bypass {
                input_sample_l = dry_sample_l;
                input_sample_r = dry_sample_r;
            } else {
                input_sample_l = input_sample_l * low + (dry_sample_l - input_sample_l) * high;
                input_sample_r = input_sample_r * low + (dry_sample_r - input_sample_r) * high;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
