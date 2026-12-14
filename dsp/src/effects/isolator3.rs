//! Isolator3 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Isolator3",
    "rsison",
    &[Parameter::new("Iso", 0.5), Parameter::new("Q", 0.0)],
)
.with_latency(1);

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
#[derive(Debug, Default)]
struct State {
    biquad_a: [f64; 21],
    biquad_b: [f64; 21],
    biquad_c: [f64; 21],
    biquad_d: [f64; 21],
    biquad_e: [f64; 21],
    biquad_f: [f64; 21],
    biquad_g: [f64; 21],
    hiquad_a: [f64; 21],
    hiquad_b: [f64; 21],
    hiquad_c: [f64; 21],
    hiquad_d: [f64; 21],
    hiquad_e: [f64; 21],
    hiquad_f: [f64; 21],
    hiquad_g: [f64; 21],
    last_sample_l: f64,
    intermediate_l: [f64; 16],
    was_pos_clip_l: bool,
    was_neg_clip_l: bool,
    last_sample_r: f64,
    intermediate_r: [f64; 16],
    was_pos_clip_r: bool,
    was_neg_clip_r: bool,
    noise: crate::noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_iso, control_q] = params;
        let mut sample_frames = left.len() as i32;
        let in_frames_to_process: i32 = sample_frames;
        let overallscale = crate::math::scale(sample_rate);
        let mut spacing: i32 = f64::floor(overallscale) as i32;
        spacing = spacing.clamp(1, 16);
        let f = f64::from(control_iso);
        let q = f64::from(control_q);
        let mut iso_freq: f64 = f * 2.0 * (1.0 - q) + f * q;
        let mut hiso_freq: f64 = (f * 2.0 - 1.0) * (1.0 - q) + f * q;
        if iso_freq > 1.0 {
            iso_freq = 1.0;
        }
        if hiso_freq < 0.0 {
            hiso_freq = 0.0;
        }
        self.biquad_a[BIQ_FREQ] = f64::powf(iso_freq, 2.0 * f64::sqrt(overallscale)) * 0.4999;
        if self.biquad_a[BIQ_FREQ] < 0.00025 {
            self.biquad_a[BIQ_FREQ] = 0.00025;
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
        self.hiquad_a[BIQ_FREQ] = f64::powf(hiso_freq, 2.0 * f64::sqrt(overallscale)) * 0.4999;
        if self.hiquad_a[BIQ_FREQ] < 0.00025 {
            self.hiquad_a[BIQ_FREQ] = 0.00025;
        }
        self.hiquad_g[BIQ_FREQ] = {
            self.hiquad_f[BIQ_FREQ] = {
                self.hiquad_e[BIQ_FREQ] = {
                    self.hiquad_d[BIQ_FREQ] = {
                        self.hiquad_c[BIQ_FREQ] = {
                            self.hiquad_b[BIQ_FREQ] = self.hiquad_a[BIQ_FREQ];
                            self.hiquad_b[BIQ_FREQ]
                        };
                        self.hiquad_c[BIQ_FREQ]
                    };
                    self.hiquad_d[BIQ_FREQ]
                };
                self.hiquad_e[BIQ_FREQ]
            };
            self.hiquad_f[BIQ_FREQ]
        };
        self.hiquad_a[BIQ_RESO] = {
            self.biquad_a[BIQ_RESO] = 4.46570214;
            self.biquad_a[BIQ_RESO]
        };
        self.hiquad_b[BIQ_RESO] = {
            self.biquad_b[BIQ_RESO] = 1.51387132;
            self.biquad_b[BIQ_RESO]
        };
        self.hiquad_c[BIQ_RESO] = {
            self.biquad_c[BIQ_RESO] = 0.93979296;
            self.biquad_c[BIQ_RESO]
        };
        self.hiquad_d[BIQ_RESO] = {
            self.biquad_d[BIQ_RESO] = 0.70710678;
            self.biquad_d[BIQ_RESO]
        };
        self.hiquad_e[BIQ_RESO] = {
            self.biquad_e[BIQ_RESO] = 0.59051105;
            self.biquad_e[BIQ_RESO]
        };
        self.hiquad_f[BIQ_RESO] = {
            self.biquad_f[BIQ_RESO] = 0.52972649;
            self.biquad_f[BIQ_RESO]
        };
        self.hiquad_g[BIQ_RESO] = {
            self.biquad_g[BIQ_RESO] = 0.50316379;
            self.biquad_g[BIQ_RESO]
        };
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
        self.hiquad_a[BIQ_A_A0] = self.hiquad_a[BIQ_A_B0];
        self.hiquad_a[BIQ_A_A1] = self.hiquad_a[BIQ_A_B1];
        self.hiquad_a[BIQ_A_A2] = self.hiquad_a[BIQ_A_B2];
        self.hiquad_a[BIQ_B_A1] = self.hiquad_a[BIQ_B_B1];
        self.hiquad_a[BIQ_B_A2] = self.hiquad_a[BIQ_B_B2];
        self.hiquad_b[BIQ_A_A0] = self.hiquad_b[BIQ_A_B0];
        self.hiquad_b[BIQ_A_A1] = self.hiquad_b[BIQ_A_B1];
        self.hiquad_b[BIQ_A_A2] = self.hiquad_b[BIQ_A_B2];
        self.hiquad_b[BIQ_B_A1] = self.hiquad_b[BIQ_B_B1];
        self.hiquad_b[BIQ_B_A2] = self.hiquad_b[BIQ_B_B2];
        self.hiquad_c[BIQ_A_A0] = self.hiquad_c[BIQ_A_B0];
        self.hiquad_c[BIQ_A_A1] = self.hiquad_c[BIQ_A_B1];
        self.hiquad_c[BIQ_A_A2] = self.hiquad_c[BIQ_A_B2];
        self.hiquad_c[BIQ_B_A1] = self.hiquad_c[BIQ_B_B1];
        self.hiquad_c[BIQ_B_A2] = self.hiquad_c[BIQ_B_B2];
        self.hiquad_d[BIQ_A_A0] = self.hiquad_d[BIQ_A_B0];
        self.hiquad_d[BIQ_A_A1] = self.hiquad_d[BIQ_A_B1];
        self.hiquad_d[BIQ_A_A2] = self.hiquad_d[BIQ_A_B2];
        self.hiquad_d[BIQ_B_A1] = self.hiquad_d[BIQ_B_B1];
        self.hiquad_d[BIQ_B_A2] = self.hiquad_d[BIQ_B_B2];
        self.hiquad_e[BIQ_A_A0] = self.hiquad_e[BIQ_A_B0];
        self.hiquad_e[BIQ_A_A1] = self.hiquad_e[BIQ_A_B1];
        self.hiquad_e[BIQ_A_A2] = self.hiquad_e[BIQ_A_B2];
        self.hiquad_e[BIQ_B_A1] = self.hiquad_e[BIQ_B_B1];
        self.hiquad_e[BIQ_B_A2] = self.hiquad_e[BIQ_B_B2];
        self.hiquad_f[BIQ_A_A0] = self.hiquad_f[BIQ_A_B0];
        self.hiquad_f[BIQ_A_A1] = self.hiquad_f[BIQ_A_B1];
        self.hiquad_f[BIQ_A_A2] = self.hiquad_f[BIQ_A_B2];
        self.hiquad_f[BIQ_B_A1] = self.hiquad_f[BIQ_B_B1];
        self.hiquad_f[BIQ_B_A2] = self.hiquad_f[BIQ_B_B2];
        self.hiquad_g[BIQ_A_A0] = self.hiquad_g[BIQ_A_B0];
        self.hiquad_g[BIQ_A_A1] = self.hiquad_g[BIQ_A_B1];
        self.hiquad_g[BIQ_A_A2] = self.hiquad_g[BIQ_A_B2];
        self.hiquad_g[BIQ_B_A1] = self.hiquad_g[BIQ_B_B1];
        self.hiquad_g[BIQ_B_A2] = self.hiquad_g[BIQ_B_B2];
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
        k = f64::tan(std::f64::consts::PI * self.hiquad_a[BIQ_FREQ]);
        norm = 1.0 / (1.0 + k / self.hiquad_a[BIQ_RESO] + k * k);
        self.hiquad_a[BIQ_A_B0] = k * k * norm;
        self.hiquad_a[BIQ_A_B1] = 2.0 * self.hiquad_a[BIQ_A_B0];
        self.hiquad_a[BIQ_A_B2] = self.hiquad_a[BIQ_A_B0];
        self.hiquad_a[BIQ_B_B1] = 2.0 * (k * k - 1.0) * norm;
        self.hiquad_a[BIQ_B_B2] = (1.0 - k / self.hiquad_a[BIQ_RESO] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.hiquad_b[BIQ_FREQ]);
        norm = 1.0 / (1.0 + k / self.hiquad_b[BIQ_RESO] + k * k);
        self.hiquad_b[BIQ_A_B0] = k * k * norm;
        self.hiquad_b[BIQ_A_B1] = 2.0 * self.hiquad_b[BIQ_A_B0];
        self.hiquad_b[BIQ_A_B2] = self.hiquad_b[BIQ_A_B0];
        self.hiquad_b[BIQ_B_B1] = 2.0 * (k * k - 1.0) * norm;
        self.hiquad_b[BIQ_B_B2] = (1.0 - k / self.hiquad_b[BIQ_RESO] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.hiquad_c[BIQ_FREQ]);
        norm = 1.0 / (1.0 + k / self.hiquad_c[BIQ_RESO] + k * k);
        self.hiquad_c[BIQ_A_B0] = k * k * norm;
        self.hiquad_c[BIQ_A_B1] = 2.0 * self.hiquad_c[BIQ_A_B0];
        self.hiquad_c[BIQ_A_B2] = self.hiquad_c[BIQ_A_B0];
        self.hiquad_c[BIQ_B_B1] = 2.0 * (k * k - 1.0) * norm;
        self.hiquad_c[BIQ_B_B2] = (1.0 - k / self.hiquad_c[BIQ_RESO] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.hiquad_d[BIQ_FREQ]);
        norm = 1.0 / (1.0 + k / self.hiquad_d[BIQ_RESO] + k * k);
        self.hiquad_d[BIQ_A_B0] = k * k * norm;
        self.hiquad_d[BIQ_A_B1] = 2.0 * self.hiquad_d[BIQ_A_B0];
        self.hiquad_d[BIQ_A_B2] = self.hiquad_d[BIQ_A_B0];
        self.hiquad_d[BIQ_B_B1] = 2.0 * (k * k - 1.0) * norm;
        self.hiquad_d[BIQ_B_B2] = (1.0 - k / self.hiquad_d[BIQ_RESO] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.hiquad_e[BIQ_FREQ]);
        norm = 1.0 / (1.0 + k / self.hiquad_e[BIQ_RESO] + k * k);
        self.hiquad_e[BIQ_A_B0] = k * k * norm;
        self.hiquad_e[BIQ_A_B1] = 2.0 * self.hiquad_e[BIQ_A_B0];
        self.hiquad_e[BIQ_A_B2] = self.hiquad_e[BIQ_A_B0];
        self.hiquad_e[BIQ_B_B1] = 2.0 * (k * k - 1.0) * norm;
        self.hiquad_e[BIQ_B_B2] = (1.0 - k / self.hiquad_e[BIQ_RESO] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.hiquad_f[BIQ_FREQ]);
        norm = 1.0 / (1.0 + k / self.hiquad_f[BIQ_RESO] + k * k);
        self.hiquad_f[BIQ_A_B0] = k * k * norm;
        self.hiquad_f[BIQ_A_B1] = 2.0 * self.hiquad_f[BIQ_A_B0];
        self.hiquad_f[BIQ_A_B2] = self.hiquad_f[BIQ_A_B0];
        self.hiquad_f[BIQ_B_B1] = 2.0 * (k * k - 1.0) * norm;
        self.hiquad_f[BIQ_B_B2] = (1.0 - k / self.hiquad_f[BIQ_RESO] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.hiquad_g[BIQ_FREQ]);
        norm = 1.0 / (1.0 + k / self.hiquad_g[BIQ_RESO] + k * k);
        self.hiquad_g[BIQ_A_B0] = k * k * norm;
        self.hiquad_g[BIQ_A_B1] = 2.0 * self.hiquad_g[BIQ_A_B0];
        self.hiquad_g[BIQ_A_B2] = self.hiquad_g[BIQ_A_B0];
        self.hiquad_g[BIQ_B_B1] = 2.0 * (k * k - 1.0) * norm;
        self.hiquad_g[BIQ_B_B2] = (1.0 - k / self.hiquad_g[BIQ_RESO] + k * k) * norm;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            sample_frames -= 1;
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            let temp: f64 = f64::from(sample_frames) / f64::from(in_frames_to_process);
            self.hiquad_a[BIQ_A0] =
                self.hiquad_a[BIQ_A_A0] * temp + self.hiquad_a[BIQ_A_B0] * (1.0 - temp);
            self.hiquad_a[BIQ_A1] =
                self.hiquad_a[BIQ_A_A1] * temp + self.hiquad_a[BIQ_A_B1] * (1.0 - temp);
            self.hiquad_a[BIQ_A2] =
                self.hiquad_a[BIQ_A_A2] * temp + self.hiquad_a[BIQ_A_B2] * (1.0 - temp);
            self.hiquad_a[BIQ_B1] =
                self.hiquad_a[BIQ_B_A1] * temp + self.hiquad_a[BIQ_B_B1] * (1.0 - temp);
            self.hiquad_a[BIQ_B2] =
                self.hiquad_a[BIQ_B_A2] * temp + self.hiquad_a[BIQ_B_B2] * (1.0 - temp);
            self.hiquad_b[BIQ_A0] =
                self.hiquad_b[BIQ_A_A0] * temp + self.hiquad_b[BIQ_A_B0] * (1.0 - temp);
            self.hiquad_b[BIQ_A1] =
                self.hiquad_b[BIQ_A_A1] * temp + self.hiquad_b[BIQ_A_B1] * (1.0 - temp);
            self.hiquad_b[BIQ_A2] =
                self.hiquad_b[BIQ_A_A2] * temp + self.hiquad_b[BIQ_A_B2] * (1.0 - temp);
            self.hiquad_b[BIQ_B1] =
                self.hiquad_b[BIQ_B_A1] * temp + self.hiquad_b[BIQ_B_B1] * (1.0 - temp);
            self.hiquad_b[BIQ_B2] =
                self.hiquad_b[BIQ_B_A2] * temp + self.hiquad_b[BIQ_B_B2] * (1.0 - temp);
            self.hiquad_c[BIQ_A0] =
                self.hiquad_c[BIQ_A_A0] * temp + self.hiquad_c[BIQ_A_B0] * (1.0 - temp);
            self.hiquad_c[BIQ_A1] =
                self.hiquad_c[BIQ_A_A1] * temp + self.hiquad_c[BIQ_A_B1] * (1.0 - temp);
            self.hiquad_c[BIQ_A2] =
                self.hiquad_c[BIQ_A_A2] * temp + self.hiquad_c[BIQ_A_B2] * (1.0 - temp);
            self.hiquad_c[BIQ_B1] =
                self.hiquad_c[BIQ_B_A1] * temp + self.hiquad_c[BIQ_B_B1] * (1.0 - temp);
            self.hiquad_c[BIQ_B2] =
                self.hiquad_c[BIQ_B_A2] * temp + self.hiquad_c[BIQ_B_B2] * (1.0 - temp);
            self.hiquad_d[BIQ_A0] =
                self.hiquad_d[BIQ_A_A0] * temp + self.hiquad_d[BIQ_A_B0] * (1.0 - temp);
            self.hiquad_d[BIQ_A1] =
                self.hiquad_d[BIQ_A_A1] * temp + self.hiquad_d[BIQ_A_B1] * (1.0 - temp);
            self.hiquad_d[BIQ_A2] =
                self.hiquad_d[BIQ_A_A2] * temp + self.hiquad_d[BIQ_A_B2] * (1.0 - temp);
            self.hiquad_d[BIQ_B1] =
                self.hiquad_d[BIQ_B_A1] * temp + self.hiquad_d[BIQ_B_B1] * (1.0 - temp);
            self.hiquad_d[BIQ_B2] =
                self.hiquad_d[BIQ_B_A2] * temp + self.hiquad_d[BIQ_B_B2] * (1.0 - temp);
            self.hiquad_e[BIQ_A0] =
                self.hiquad_e[BIQ_A_A0] * temp + self.hiquad_e[BIQ_A_B0] * (1.0 - temp);
            self.hiquad_e[BIQ_A1] =
                self.hiquad_e[BIQ_A_A1] * temp + self.hiquad_e[BIQ_A_B1] * (1.0 - temp);
            self.hiquad_e[BIQ_A2] =
                self.hiquad_e[BIQ_A_A2] * temp + self.hiquad_e[BIQ_A_B2] * (1.0 - temp);
            self.hiquad_e[BIQ_B1] =
                self.hiquad_e[BIQ_B_A1] * temp + self.hiquad_e[BIQ_B_B1] * (1.0 - temp);
            self.hiquad_e[BIQ_B2] =
                self.hiquad_e[BIQ_B_A2] * temp + self.hiquad_e[BIQ_B_B2] * (1.0 - temp);
            self.hiquad_f[BIQ_A0] =
                self.hiquad_f[BIQ_A_A0] * temp + self.hiquad_f[BIQ_A_B0] * (1.0 - temp);
            self.hiquad_f[BIQ_A1] =
                self.hiquad_f[BIQ_A_A1] * temp + self.hiquad_f[BIQ_A_B1] * (1.0 - temp);
            self.hiquad_f[BIQ_A2] =
                self.hiquad_f[BIQ_A_A2] * temp + self.hiquad_f[BIQ_A_B2] * (1.0 - temp);
            self.hiquad_f[BIQ_B1] =
                self.hiquad_f[BIQ_B_A1] * temp + self.hiquad_f[BIQ_B_B1] * (1.0 - temp);
            self.hiquad_f[BIQ_B2] =
                self.hiquad_f[BIQ_B_A2] * temp + self.hiquad_f[BIQ_B_B2] * (1.0 - temp);
            self.hiquad_g[BIQ_A0] =
                self.hiquad_g[BIQ_A_A0] * temp + self.hiquad_g[BIQ_A_B0] * (1.0 - temp);
            self.hiquad_g[BIQ_A1] =
                self.hiquad_g[BIQ_A_A1] * temp + self.hiquad_g[BIQ_A_B1] * (1.0 - temp);
            self.hiquad_g[BIQ_A2] =
                self.hiquad_g[BIQ_A_A2] * temp + self.hiquad_g[BIQ_A_B2] * (1.0 - temp);
            self.hiquad_g[BIQ_B1] =
                self.hiquad_g[BIQ_B_A1] * temp + self.hiquad_g[BIQ_B_B1] * (1.0 - temp);
            self.hiquad_g[BIQ_B2] =
                self.hiquad_g[BIQ_B_A2] * temp + self.hiquad_g[BIQ_B_B2] * (1.0 - temp);
            let mut out_sample: f64 =
                input_sample_l * self.hiquad_a[BIQ_A0] + self.hiquad_a[BIQ_S_L1];
            self.hiquad_a[BIQ_S_L1] = input_sample_l * self.hiquad_a[BIQ_A1]
                - out_sample * self.hiquad_a[BIQ_B1]
                + self.hiquad_a[BIQ_S_L2];
            self.hiquad_a[BIQ_S_L2] =
                input_sample_l * self.hiquad_a[BIQ_A2] - out_sample * self.hiquad_a[BIQ_B2];
            input_sample_l = out_sample;
            out_sample = input_sample_r * self.hiquad_a[BIQ_A0] + self.hiquad_a[BIQ_S_R1];
            self.hiquad_a[BIQ_S_R1] = input_sample_r * self.hiquad_a[BIQ_A1]
                - out_sample * self.hiquad_a[BIQ_B1]
                + self.hiquad_a[BIQ_S_R2];
            self.hiquad_a[BIQ_S_R2] =
                input_sample_r * self.hiquad_a[BIQ_A2] - out_sample * self.hiquad_a[BIQ_B2];
            input_sample_r = out_sample;
            out_sample = input_sample_l * self.hiquad_b[BIQ_A0] + self.hiquad_b[BIQ_S_L1];
            self.hiquad_b[BIQ_S_L1] = input_sample_l * self.hiquad_b[BIQ_A1]
                - out_sample * self.hiquad_b[BIQ_B1]
                + self.hiquad_b[BIQ_S_L2];
            self.hiquad_b[BIQ_S_L2] =
                input_sample_l * self.hiquad_b[BIQ_A2] - out_sample * self.hiquad_b[BIQ_B2];
            input_sample_l = out_sample;
            out_sample = input_sample_r * self.hiquad_b[BIQ_A0] + self.hiquad_b[BIQ_S_R1];
            self.hiquad_b[BIQ_S_R1] = input_sample_r * self.hiquad_b[BIQ_A1]
                - out_sample * self.hiquad_b[BIQ_B1]
                + self.hiquad_b[BIQ_S_R2];
            self.hiquad_b[BIQ_S_R2] =
                input_sample_r * self.hiquad_b[BIQ_A2] - out_sample * self.hiquad_b[BIQ_B2];
            input_sample_r = out_sample;
            out_sample = input_sample_l * self.hiquad_c[BIQ_A0] + self.hiquad_c[BIQ_S_L1];
            self.hiquad_c[BIQ_S_L1] = input_sample_l * self.hiquad_c[BIQ_A1]
                - out_sample * self.hiquad_c[BIQ_B1]
                + self.hiquad_c[BIQ_S_L2];
            self.hiquad_c[BIQ_S_L2] =
                input_sample_l * self.hiquad_c[BIQ_A2] - out_sample * self.hiquad_c[BIQ_B2];
            input_sample_l = out_sample;
            out_sample = input_sample_r * self.hiquad_c[BIQ_A0] + self.hiquad_c[BIQ_S_R1];
            self.hiquad_c[BIQ_S_R1] = input_sample_r * self.hiquad_c[BIQ_A1]
                - out_sample * self.hiquad_c[BIQ_B1]
                + self.hiquad_c[BIQ_S_R2];
            self.hiquad_c[BIQ_S_R2] =
                input_sample_r * self.hiquad_c[BIQ_A2] - out_sample * self.hiquad_c[BIQ_B2];
            input_sample_r = out_sample;
            out_sample = input_sample_l * self.hiquad_d[BIQ_A0] + self.hiquad_d[BIQ_S_L1];
            self.hiquad_d[BIQ_S_L1] = input_sample_l * self.hiquad_d[BIQ_A1]
                - out_sample * self.hiquad_d[BIQ_B1]
                + self.hiquad_d[BIQ_S_L2];
            self.hiquad_d[BIQ_S_L2] =
                input_sample_l * self.hiquad_d[BIQ_A2] - out_sample * self.hiquad_d[BIQ_B2];
            input_sample_l = out_sample;
            out_sample = input_sample_r * self.hiquad_d[BIQ_A0] + self.hiquad_d[BIQ_S_R1];
            self.hiquad_d[BIQ_S_R1] = input_sample_r * self.hiquad_d[BIQ_A1]
                - out_sample * self.hiquad_d[BIQ_B1]
                + self.hiquad_d[BIQ_S_R2];
            self.hiquad_d[BIQ_S_R2] =
                input_sample_r * self.hiquad_d[BIQ_A2] - out_sample * self.hiquad_d[BIQ_B2];
            input_sample_r = out_sample;
            out_sample = input_sample_l * self.hiquad_e[BIQ_A0] + self.hiquad_e[BIQ_S_L1];
            self.hiquad_e[BIQ_S_L1] = input_sample_l * self.hiquad_e[BIQ_A1]
                - out_sample * self.hiquad_e[BIQ_B1]
                + self.hiquad_e[BIQ_S_L2];
            self.hiquad_e[BIQ_S_L2] =
                input_sample_l * self.hiquad_e[BIQ_A2] - out_sample * self.hiquad_e[BIQ_B2];
            input_sample_l = out_sample;
            out_sample = input_sample_r * self.hiquad_e[BIQ_A0] + self.hiquad_e[BIQ_S_R1];
            self.hiquad_e[BIQ_S_R1] = input_sample_r * self.hiquad_e[BIQ_A1]
                - out_sample * self.hiquad_e[BIQ_B1]
                + self.hiquad_e[BIQ_S_R2];
            self.hiquad_e[BIQ_S_R2] =
                input_sample_r * self.hiquad_e[BIQ_A2] - out_sample * self.hiquad_e[BIQ_B2];
            input_sample_r = out_sample;
            out_sample = input_sample_l * self.hiquad_f[BIQ_A0] + self.hiquad_f[BIQ_S_L1];
            self.hiquad_f[BIQ_S_L1] = input_sample_l * self.hiquad_f[BIQ_A1]
                - out_sample * self.hiquad_f[BIQ_B1]
                + self.hiquad_f[BIQ_S_L2];
            self.hiquad_f[BIQ_S_L2] =
                input_sample_l * self.hiquad_f[BIQ_A2] - out_sample * self.hiquad_f[BIQ_B2];
            input_sample_l = out_sample;
            out_sample = input_sample_r * self.hiquad_f[BIQ_A0] + self.hiquad_f[BIQ_S_R1];
            self.hiquad_f[BIQ_S_R1] = input_sample_r * self.hiquad_f[BIQ_A1]
                - out_sample * self.hiquad_f[BIQ_B1]
                + self.hiquad_f[BIQ_S_R2];
            self.hiquad_f[BIQ_S_R2] =
                input_sample_r * self.hiquad_f[BIQ_A2] - out_sample * self.hiquad_f[BIQ_B2];
            input_sample_r = out_sample;
            out_sample = input_sample_l * self.hiquad_g[BIQ_A0] + self.hiquad_g[BIQ_S_L1];
            self.hiquad_g[BIQ_S_L1] = input_sample_l * self.hiquad_g[BIQ_A1]
                - out_sample * self.hiquad_g[BIQ_B1]
                + self.hiquad_g[BIQ_S_L2];
            self.hiquad_g[BIQ_S_L2] =
                input_sample_l * self.hiquad_g[BIQ_A2] - out_sample * self.hiquad_g[BIQ_B2];
            input_sample_l = out_sample;
            out_sample = input_sample_r * self.hiquad_g[BIQ_A0] + self.hiquad_g[BIQ_S_R1];
            self.hiquad_g[BIQ_S_R1] = input_sample_r * self.hiquad_g[BIQ_A1]
                - out_sample * self.hiquad_g[BIQ_B1]
                + self.hiquad_g[BIQ_S_R2];
            self.hiquad_g[BIQ_S_R2] =
                input_sample_r * self.hiquad_g[BIQ_A2] - out_sample * self.hiquad_g[BIQ_B2];
            input_sample_r = out_sample;
            input_sample_l = dry_sample_l - input_sample_l;
            input_sample_r = dry_sample_r - input_sample_r;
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
            out_sample = input_sample_l * self.biquad_a[BIQ_A0] + self.biquad_a[BIQ_S_L1];
            self.biquad_a[BIQ_S_L1] = input_sample_l * self.biquad_a[BIQ_A1]
                - out_sample * self.biquad_a[BIQ_B1]
                + self.biquad_a[BIQ_S_L2];
            self.biquad_a[BIQ_S_L2] =
                input_sample_l * self.biquad_a[BIQ_A2] - out_sample * self.biquad_a[BIQ_B2];
            input_sample_l = out_sample;
            out_sample = input_sample_r * self.biquad_a[BIQ_A0] + self.biquad_a[BIQ_S_R1];
            self.biquad_a[BIQ_S_R1] = input_sample_r * self.biquad_a[BIQ_A1]
                - out_sample * self.biquad_a[BIQ_B1]
                + self.biquad_a[BIQ_S_R2];
            self.biquad_a[BIQ_S_R2] =
                input_sample_r * self.biquad_a[BIQ_A2] - out_sample * self.biquad_a[BIQ_B2];
            input_sample_r = out_sample;
            out_sample = input_sample_l * self.biquad_b[BIQ_A0] + self.biquad_b[BIQ_S_L1];
            self.biquad_b[BIQ_S_L1] = input_sample_l * self.biquad_b[BIQ_A1]
                - out_sample * self.biquad_b[BIQ_B1]
                + self.biquad_b[BIQ_S_L2];
            self.biquad_b[BIQ_S_L2] =
                input_sample_l * self.biquad_b[BIQ_A2] - out_sample * self.biquad_b[BIQ_B2];
            input_sample_l = out_sample;
            out_sample = input_sample_r * self.biquad_b[BIQ_A0] + self.biquad_b[BIQ_S_R1];
            self.biquad_b[BIQ_S_R1] = input_sample_r * self.biquad_b[BIQ_A1]
                - out_sample * self.biquad_b[BIQ_B1]
                + self.biquad_b[BIQ_S_R2];
            self.biquad_b[BIQ_S_R2] =
                input_sample_r * self.biquad_b[BIQ_A2] - out_sample * self.biquad_b[BIQ_B2];
            input_sample_r = out_sample;
            out_sample = input_sample_l * self.biquad_c[BIQ_A0] + self.biquad_c[BIQ_S_L1];
            self.biquad_c[BIQ_S_L1] = input_sample_l * self.biquad_c[BIQ_A1]
                - out_sample * self.biquad_c[BIQ_B1]
                + self.biquad_c[BIQ_S_L2];
            self.biquad_c[BIQ_S_L2] =
                input_sample_l * self.biquad_c[BIQ_A2] - out_sample * self.biquad_c[BIQ_B2];
            input_sample_l = out_sample;
            out_sample = input_sample_r * self.biquad_c[BIQ_A0] + self.biquad_c[BIQ_S_R1];
            self.biquad_c[BIQ_S_R1] = input_sample_r * self.biquad_c[BIQ_A1]
                - out_sample * self.biquad_c[BIQ_B1]
                + self.biquad_c[BIQ_S_R2];
            self.biquad_c[BIQ_S_R2] =
                input_sample_r * self.biquad_c[BIQ_A2] - out_sample * self.biquad_c[BIQ_B2];
            input_sample_r = out_sample;
            out_sample = input_sample_l * self.biquad_d[BIQ_A0] + self.biquad_d[BIQ_S_L1];
            self.biquad_d[BIQ_S_L1] = input_sample_l * self.biquad_d[BIQ_A1]
                - out_sample * self.biquad_d[BIQ_B1]
                + self.biquad_d[BIQ_S_L2];
            self.biquad_d[BIQ_S_L2] =
                input_sample_l * self.biquad_d[BIQ_A2] - out_sample * self.biquad_d[BIQ_B2];
            input_sample_l = out_sample;
            out_sample = input_sample_r * self.biquad_d[BIQ_A0] + self.biquad_d[BIQ_S_R1];
            self.biquad_d[BIQ_S_R1] = input_sample_r * self.biquad_d[BIQ_A1]
                - out_sample * self.biquad_d[BIQ_B1]
                + self.biquad_d[BIQ_S_R2];
            self.biquad_d[BIQ_S_R2] =
                input_sample_r * self.biquad_d[BIQ_A2] - out_sample * self.biquad_d[BIQ_B2];
            input_sample_r = out_sample;
            out_sample = input_sample_l * self.biquad_e[BIQ_A0] + self.biquad_e[BIQ_S_L1];
            self.biquad_e[BIQ_S_L1] = input_sample_l * self.biquad_e[BIQ_A1]
                - out_sample * self.biquad_e[BIQ_B1]
                + self.biquad_e[BIQ_S_L2];
            self.biquad_e[BIQ_S_L2] =
                input_sample_l * self.biquad_e[BIQ_A2] - out_sample * self.biquad_e[BIQ_B2];
            input_sample_l = out_sample;
            out_sample = input_sample_r * self.biquad_e[BIQ_A0] + self.biquad_e[BIQ_S_R1];
            self.biquad_e[BIQ_S_R1] = input_sample_r * self.biquad_e[BIQ_A1]
                - out_sample * self.biquad_e[BIQ_B1]
                + self.biquad_e[BIQ_S_R2];
            self.biquad_e[BIQ_S_R2] =
                input_sample_r * self.biquad_e[BIQ_A2] - out_sample * self.biquad_e[BIQ_B2];
            input_sample_r = out_sample;
            out_sample = input_sample_l * self.biquad_f[BIQ_A0] + self.biquad_f[BIQ_S_L1];
            self.biquad_f[BIQ_S_L1] = input_sample_l * self.biquad_f[BIQ_A1]
                - out_sample * self.biquad_f[BIQ_B1]
                + self.biquad_f[BIQ_S_L2];
            self.biquad_f[BIQ_S_L2] =
                input_sample_l * self.biquad_f[BIQ_A2] - out_sample * self.biquad_f[BIQ_B2];
            input_sample_l = out_sample;
            out_sample = input_sample_r * self.biquad_f[BIQ_A0] + self.biquad_f[BIQ_S_R1];
            self.biquad_f[BIQ_S_R1] = input_sample_r * self.biquad_f[BIQ_A1]
                - out_sample * self.biquad_f[BIQ_B1]
                + self.biquad_f[BIQ_S_R2];
            self.biquad_f[BIQ_S_R2] =
                input_sample_r * self.biquad_f[BIQ_A2] - out_sample * self.biquad_f[BIQ_B2];
            input_sample_r = out_sample;
            out_sample = input_sample_l * self.biquad_g[BIQ_A0] + self.biquad_g[BIQ_S_L1];
            self.biquad_g[BIQ_S_L1] = input_sample_l * self.biquad_g[BIQ_A1]
                - out_sample * self.biquad_g[BIQ_B1]
                + self.biquad_g[BIQ_S_L2];
            self.biquad_g[BIQ_S_L2] =
                input_sample_l * self.biquad_g[BIQ_A2] - out_sample * self.biquad_g[BIQ_B2];
            input_sample_l = out_sample;
            out_sample = input_sample_r * self.biquad_g[BIQ_A0] + self.biquad_g[BIQ_S_R1];
            self.biquad_g[BIQ_S_R1] = input_sample_r * self.biquad_g[BIQ_A1]
                - out_sample * self.biquad_g[BIQ_B1]
                + self.biquad_g[BIQ_S_R2];
            self.biquad_g[BIQ_S_R2] =
                input_sample_r * self.biquad_g[BIQ_A2] - out_sample * self.biquad_g[BIQ_B2];
            input_sample_r = out_sample;
            input_sample_l = input_sample_l.clamp(-4.0, 4.0);
            if self.was_pos_clip_l {
                if input_sample_l < self.last_sample_l {
                    self.last_sample_l = 0.7058208 + input_sample_l * 0.2609148;
                } else {
                    self.last_sample_l = 0.2491717 + self.last_sample_l * 0.7390851;
                }
            }
            self.was_pos_clip_l = false;
            if input_sample_l > 0.9549925859 {
                self.was_pos_clip_l = true;
                input_sample_l = 0.7058208 + self.last_sample_l * 0.2609148;
            }
            if self.was_neg_clip_l {
                if input_sample_l > self.last_sample_l {
                    self.last_sample_l = -0.7058208 + input_sample_l * 0.2609148;
                } else {
                    self.last_sample_l = -0.2491717 + self.last_sample_l * 0.7390851;
                }
            }
            self.was_neg_clip_l = false;
            if input_sample_l < -0.9549925859 {
                self.was_neg_clip_l = true;
                input_sample_l = -0.7058208 + self.last_sample_l * 0.2609148;
            }
            self.intermediate_l[spacing as usize] = input_sample_l;
            input_sample_l = self.last_sample_l;
            {
                let mut x: i32 = spacing;
                while x > 0 {
                    self.intermediate_l[(x - 1) as usize] = self.intermediate_l[x as usize];
                    x -= 1;
                }
            }
            self.last_sample_l = self.intermediate_l[0];
            input_sample_r = input_sample_r.clamp(-4.0, 4.0);
            if self.was_pos_clip_r {
                if input_sample_r < self.last_sample_r {
                    self.last_sample_r = 0.7058208 + input_sample_r * 0.2609148;
                } else {
                    self.last_sample_r = 0.2491717 + self.last_sample_r * 0.7390851;
                }
            }
            self.was_pos_clip_r = false;
            if input_sample_r > 0.9549925859 {
                self.was_pos_clip_r = true;
                input_sample_r = 0.7058208 + self.last_sample_r * 0.2609148;
            }
            if self.was_neg_clip_r {
                if input_sample_r > self.last_sample_r {
                    self.last_sample_r = -0.7058208 + input_sample_r * 0.2609148;
                } else {
                    self.last_sample_r = -0.2491717 + self.last_sample_r * 0.7390851;
                }
            }
            self.was_neg_clip_r = false;
            if input_sample_r < -0.9549925859 {
                self.was_neg_clip_r = true;
                input_sample_r = -0.7058208 + self.last_sample_r * 0.2609148;
            }
            self.intermediate_r[spacing as usize] = input_sample_r;
            input_sample_r = self.last_sample_r;
            {
                let mut x: i32 = spacing;
                while x > 0 {
                    self.intermediate_r[(x - 1) as usize] = self.intermediate_r[x as usize];
                    x -= 1;
                }
            }
            self.last_sample_r = self.intermediate_r[0];
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
