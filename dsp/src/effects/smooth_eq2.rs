//! SmoothEQ2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "SmoothEQ2",
    "rssme2",
    &[
        Parameter::new("High", 0.5),
        Parameter::new("HMid", 0.5),
        Parameter::new("LMid", 0.5),
        Parameter::new("Bass", 0.5),
        Parameter::new("HighF", 0.5),
        Parameter::new("HMidF", 0.5),
        Parameter::new("LMidF", 0.5),
        Parameter::new("BassF", 0.5),
    ],
);

const BIQ_FREQ: usize = 0;
const BIQ_RESO: usize = 1;
const BIQ_A0: usize = 2;
const BIQ_A1: usize = 3;
const BIQ_A2: usize = 4;
const BIQ_B1: usize = 5;
const BIQ_B2: usize = 6;
const BIQ_S_L1: usize = 7;
const BIQ_S_L2: usize = 8;
const BIQ_S_R1: usize = 9;
const BIQ_S_R2: usize = 10;
#[derive(Debug, Default)]
struct State {
    high_a: [f64; 11],
    high_b: [f64; 11],
    high_c: [f64; 11],
    high_liir: f64,
    high_riir: f64,
    mid_a: [f64; 11],
    mid_b: [f64; 11],
    mid_c: [f64; 11],
    mid_liir: f64,
    mid_riir: f64,
    low_a: [f64; 11],
    low_b: [f64; 11],
    low_c: [f64; 11],
    low_liir: f64,
    low_riir: f64,
    noise: crate::noise::Stereo,
}

impl Kernel<8> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 8],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_high, control_h_mid, control_l_mid, control_bass, control_high_f, control_h_mid_f, control_l_mid_f, control_bass_f] =
            params;
        let mut treble_gain = (f64::from(control_high) - 0.5) * 2.0;
        treble_gain = 1.0 + treble_gain * f64::abs(treble_gain) * f64::abs(treble_gain);
        let mut highmid_gain = (f64::from(control_h_mid) - 0.5) * 2.0;
        highmid_gain = 1.0 + highmid_gain * f64::abs(highmid_gain) * f64::abs(highmid_gain);
        let mut lowmid_gain = (f64::from(control_l_mid) - 0.5) * 2.0;
        lowmid_gain = 1.0 + lowmid_gain * f64::abs(lowmid_gain) * f64::abs(lowmid_gain);
        let mut bass_gain = (f64::from(control_bass) - 0.5) * 2.0;
        bass_gain = 1.0 + bass_gain * f64::abs(bass_gain) * f64::abs(bass_gain);
        let treble_ref = f64::from(control_high_f) - 0.5;
        let highmid_ref = f64::from(control_h_mid_f) - 0.5;
        let lowmid_ref = f64::from(control_l_mid_f) - 0.5;
        let bass_ref = f64::from(control_bass_f) - 0.5;
        let high_f: f64 = 0.75 + (treble_ref + treble_ref + treble_ref + highmid_ref) * 0.125;
        let bass_f: f64 = 0.25 + (lowmid_ref + bass_ref + bass_ref + bass_ref) * 0.125;
        let mid_f: f64 = high_f * 0.5 + bass_f * 0.5 + (highmid_ref + lowmid_ref) * 0.125;
        let high_q: f64 = (1.0 + (highmid_ref - treble_ref)).clamp(0.125, 4.0);
        let mid_q: f64 = (1.0 + (lowmid_ref - highmid_ref)).clamp(0.125, 4.0);
        let low_q: f64 = (1.0 + (bass_ref - lowmid_ref)).clamp(0.125, 4.0);
        self.high_a[BIQ_FREQ] = f64::powf(high_f, 3.0) * 20000.0 / sample_rate;
        self.high_c[BIQ_FREQ] = {
            self.high_b[BIQ_FREQ] = {
                self.high_a[BIQ_FREQ] = self.high_a[BIQ_FREQ].clamp(0.00025, 0.4999);
                self.high_a[BIQ_FREQ]
            };
            self.high_b[BIQ_FREQ]
        };
        let high_freq = f64::powf(high_f, 3.0) * 20000.0;
        let mut omega: f64 = 2.0 * std::f64::consts::PI * (high_freq / sample_rate);
        let mut k: f64 = 2.0 - f64::cos(omega);
        let high_coef: f64 = -f64::sqrt(k * k - 1.0) + k;
        self.high_a[BIQ_RESO] = 2.2469796 * high_q;
        self.high_b[BIQ_RESO] = 0.80193774 * high_q;
        self.high_c[BIQ_RESO] = 0.55495813 * high_q;
        self.mid_a[BIQ_FREQ] = f64::powf(mid_f, 3.0) * 20000.0 / sample_rate;
        self.mid_c[BIQ_FREQ] = {
            self.mid_b[BIQ_FREQ] = {
                self.mid_a[BIQ_FREQ] = self.mid_a[BIQ_FREQ].clamp(0.00025, 0.4999);
                self.mid_a[BIQ_FREQ]
            };
            self.mid_b[BIQ_FREQ]
        };
        let mid_freq = f64::powf(mid_f, 3.0) * 20000.0;
        omega = 2.0 * std::f64::consts::PI * (mid_freq / sample_rate);
        k = 2.0 - f64::cos(omega);
        let mid_coef: f64 = -f64::sqrt(k * k - 1.0) + k;
        self.mid_a[BIQ_RESO] = 2.2469796 * mid_q;
        self.mid_b[BIQ_RESO] = 0.80193774 * mid_q;
        self.mid_c[BIQ_RESO] = 0.55495813 * mid_q;
        self.low_a[BIQ_FREQ] = f64::powf(bass_f, 3.0) * 20000.0 / sample_rate;
        self.low_c[BIQ_FREQ] = {
            self.low_b[BIQ_FREQ] = {
                self.low_a[BIQ_FREQ] = self.low_a[BIQ_FREQ].clamp(0.00025, 0.4999);
                self.low_a[BIQ_FREQ]
            };
            self.low_b[BIQ_FREQ]
        };
        let low_freq = f64::powf(bass_f, 3.0) * 20000.0;
        omega = 2.0 * std::f64::consts::PI * (low_freq / sample_rate);
        k = 2.0 - f64::cos(omega);
        let low_coef: f64 = -f64::sqrt(k * k - 1.0) + k;
        self.low_a[BIQ_RESO] = 2.2469796 * low_q;
        self.low_b[BIQ_RESO] = 0.80193774 * low_q;
        self.low_c[BIQ_RESO] = 0.55495813 * low_q;
        k = f64::tan(std::f64::consts::PI * self.high_a[BIQ_FREQ]);
        let mut norm: f64 = 1.0 / (1.0 + k / self.high_a[BIQ_RESO] + k * k);
        self.high_a[BIQ_A0] = k * k * norm;
        self.high_a[BIQ_A1] = 2.0 * self.high_a[BIQ_A0];
        self.high_a[BIQ_A2] = self.high_a[BIQ_A0];
        self.high_a[BIQ_B1] = 2.0 * (k * k - 1.0) * norm;
        self.high_a[BIQ_B2] = (1.0 - k / self.high_a[BIQ_RESO] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.high_b[BIQ_FREQ]);
        norm = 1.0 / (1.0 + k / self.high_b[BIQ_RESO] + k * k);
        self.high_b[BIQ_A0] = k * k * norm;
        self.high_b[BIQ_A1] = 2.0 * self.high_b[BIQ_A0];
        self.high_b[BIQ_A2] = self.high_b[BIQ_A0];
        self.high_b[BIQ_B1] = 2.0 * (k * k - 1.0) * norm;
        self.high_b[BIQ_B2] = (1.0 - k / self.high_b[BIQ_RESO] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.high_c[BIQ_FREQ]);
        norm = 1.0 / (1.0 + k / self.high_c[BIQ_RESO] + k * k);
        self.high_c[BIQ_A0] = k * k * norm;
        self.high_c[BIQ_A1] = 2.0 * self.high_c[BIQ_A0];
        self.high_c[BIQ_A2] = self.high_c[BIQ_A0];
        self.high_c[BIQ_B1] = 2.0 * (k * k - 1.0) * norm;
        self.high_c[BIQ_B2] = (1.0 - k / self.high_c[BIQ_RESO] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.mid_a[BIQ_FREQ]);
        norm = 1.0 / (1.0 + k / self.mid_a[BIQ_RESO] + k * k);
        self.mid_a[BIQ_A0] = k * k * norm;
        self.mid_a[BIQ_A1] = 2.0 * self.mid_a[BIQ_A0];
        self.mid_a[BIQ_A2] = self.mid_a[BIQ_A0];
        self.mid_a[BIQ_B1] = 2.0 * (k * k - 1.0) * norm;
        self.mid_a[BIQ_B2] = (1.0 - k / self.mid_a[BIQ_RESO] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.mid_b[BIQ_FREQ]);
        norm = 1.0 / (1.0 + k / self.mid_b[BIQ_RESO] + k * k);
        self.mid_b[BIQ_A0] = k * k * norm;
        self.mid_b[BIQ_A1] = 2.0 * self.mid_b[BIQ_A0];
        self.mid_b[BIQ_A2] = self.mid_b[BIQ_A0];
        self.mid_b[BIQ_B1] = 2.0 * (k * k - 1.0) * norm;
        self.mid_b[BIQ_B2] = (1.0 - k / self.mid_b[BIQ_RESO] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.mid_c[BIQ_FREQ]);
        norm = 1.0 / (1.0 + k / self.mid_c[BIQ_RESO] + k * k);
        self.mid_c[BIQ_A0] = k * k * norm;
        self.mid_c[BIQ_A1] = 2.0 * self.mid_c[BIQ_A0];
        self.mid_c[BIQ_A2] = self.mid_c[BIQ_A0];
        self.mid_c[BIQ_B1] = 2.0 * (k * k - 1.0) * norm;
        self.mid_c[BIQ_B2] = (1.0 - k / self.mid_c[BIQ_RESO] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.low_a[BIQ_FREQ]);
        norm = 1.0 / (1.0 + k / self.low_a[BIQ_RESO] + k * k);
        self.low_a[BIQ_A0] = k * k * norm;
        self.low_a[BIQ_A1] = 2.0 * self.low_a[BIQ_A0];
        self.low_a[BIQ_A2] = self.low_a[BIQ_A0];
        self.low_a[BIQ_B1] = 2.0 * (k * k - 1.0) * norm;
        self.low_a[BIQ_B2] = (1.0 - k / self.low_a[BIQ_RESO] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.low_b[BIQ_FREQ]);
        norm = 1.0 / (1.0 + k / self.low_b[BIQ_RESO] + k * k);
        self.low_b[BIQ_A0] = k * k * norm;
        self.low_b[BIQ_A1] = 2.0 * self.low_b[BIQ_A0];
        self.low_b[BIQ_A2] = self.low_b[BIQ_A0];
        self.low_b[BIQ_B1] = 2.0 * (k * k - 1.0) * norm;
        self.low_b[BIQ_B2] = (1.0 - k / self.low_b[BIQ_RESO] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.low_c[BIQ_FREQ]);
        norm = 1.0 / (1.0 + k / self.low_c[BIQ_RESO] + k * k);
        self.low_c[BIQ_A0] = k * k * norm;
        self.low_c[BIQ_A1] = 2.0 * self.low_c[BIQ_A0];
        self.low_c[BIQ_A2] = self.low_c[BIQ_A0];
        self.low_c[BIQ_B1] = 2.0 * (k * k - 1.0) * norm;
        self.low_c[BIQ_B2] = (1.0 - k / self.low_c[BIQ_RESO] + k * k) * norm;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut treble_l: f64 = input_sample_l;
            let mut out_sample: f64 = treble_l * self.high_a[BIQ_A0] + self.high_a[BIQ_S_L1];
            self.high_a[BIQ_S_L1] = treble_l * self.high_a[BIQ_A1]
                - out_sample * self.high_a[BIQ_B1]
                + self.high_a[BIQ_S_L2];
            self.high_a[BIQ_S_L2] =
                treble_l * self.high_a[BIQ_A2] - out_sample * self.high_a[BIQ_B2];
            crate::biquad::bound_history::<16>(&mut self.high_a, BIQ_S_L1);
            let mut highmid_l: f64 = out_sample;
            treble_l -= highmid_l;
            out_sample = highmid_l * self.mid_a[BIQ_A0] + self.mid_a[BIQ_S_L1];
            self.mid_a[BIQ_S_L1] = highmid_l * self.mid_a[BIQ_A1] - out_sample * self.mid_a[BIQ_B1]
                + self.mid_a[BIQ_S_L2];
            self.mid_a[BIQ_S_L2] = highmid_l * self.mid_a[BIQ_A2] - out_sample * self.mid_a[BIQ_B2];
            crate::biquad::bound_history::<16>(&mut self.mid_a, BIQ_S_L1);
            let mut lowmid_l: f64 = out_sample;
            highmid_l -= lowmid_l;
            out_sample = lowmid_l * self.low_a[BIQ_A0] + self.low_a[BIQ_S_L1];
            self.low_a[BIQ_S_L1] = lowmid_l * self.low_a[BIQ_A1] - out_sample * self.low_a[BIQ_B1]
                + self.low_a[BIQ_S_L2];
            self.low_a[BIQ_S_L2] = lowmid_l * self.low_a[BIQ_A2] - out_sample * self.low_a[BIQ_B2];
            crate::biquad::bound_history::<16>(&mut self.low_a, BIQ_S_L1);
            let mut bass_l: f64 = out_sample;
            lowmid_l -= bass_l;
            treble_l = bass_l * bass_gain
                + lowmid_l * lowmid_gain
                + highmid_l * highmid_gain
                + treble_l * treble_gain;
            out_sample = treble_l * self.high_b[BIQ_A0] + self.high_b[BIQ_S_L1];
            self.high_b[BIQ_S_L1] = treble_l * self.high_b[BIQ_A1]
                - out_sample * self.high_b[BIQ_B1]
                + self.high_b[BIQ_S_L2];
            self.high_b[BIQ_S_L2] =
                treble_l * self.high_b[BIQ_A2] - out_sample * self.high_b[BIQ_B2];
            crate::biquad::bound_history::<16>(&mut self.high_b, BIQ_S_L1);
            highmid_l = out_sample;
            treble_l -= highmid_l;
            out_sample = highmid_l * self.mid_b[BIQ_A0] + self.mid_b[BIQ_S_L1];
            self.mid_b[BIQ_S_L1] = highmid_l * self.mid_b[BIQ_A1] - out_sample * self.mid_b[BIQ_B1]
                + self.mid_b[BIQ_S_L2];
            self.mid_b[BIQ_S_L2] = highmid_l * self.mid_b[BIQ_A2] - out_sample * self.mid_b[BIQ_B2];
            crate::biquad::bound_history::<16>(&mut self.mid_b, BIQ_S_L1);
            lowmid_l = out_sample;
            highmid_l -= lowmid_l;
            out_sample = lowmid_l * self.low_b[BIQ_A0] + self.low_b[BIQ_S_L1];
            self.low_b[BIQ_S_L1] = lowmid_l * self.low_b[BIQ_A1] - out_sample * self.low_b[BIQ_B1]
                + self.low_b[BIQ_S_L2];
            self.low_b[BIQ_S_L2] = lowmid_l * self.low_b[BIQ_A2] - out_sample * self.low_b[BIQ_B2];
            crate::biquad::bound_history::<16>(&mut self.low_b, BIQ_S_L1);
            bass_l = out_sample;
            lowmid_l -= bass_l;
            treble_l = bass_l * bass_gain
                + lowmid_l * lowmid_gain
                + highmid_l * highmid_gain
                + treble_l * treble_gain;
            out_sample = treble_l * self.high_c[BIQ_A0] + self.high_c[BIQ_S_L1];
            self.high_c[BIQ_S_L1] = treble_l * self.high_c[BIQ_A1]
                - out_sample * self.high_c[BIQ_B1]
                + self.high_c[BIQ_S_L2];
            self.high_c[BIQ_S_L2] =
                treble_l * self.high_c[BIQ_A2] - out_sample * self.high_c[BIQ_B2];
            crate::biquad::bound_history::<16>(&mut self.high_c, BIQ_S_L1);
            highmid_l = out_sample;
            treble_l -= highmid_l;
            out_sample = highmid_l * self.mid_c[BIQ_A0] + self.mid_c[BIQ_S_L1];
            self.mid_c[BIQ_S_L1] = highmid_l * self.mid_c[BIQ_A1] - out_sample * self.mid_c[BIQ_B1]
                + self.mid_c[BIQ_S_L2];
            self.mid_c[BIQ_S_L2] = highmid_l * self.mid_c[BIQ_A2] - out_sample * self.mid_c[BIQ_B2];
            crate::biquad::bound_history::<16>(&mut self.mid_c, BIQ_S_L1);
            lowmid_l = out_sample;
            highmid_l -= lowmid_l;
            out_sample = lowmid_l * self.low_c[BIQ_A0] + self.low_c[BIQ_S_L1];
            self.low_c[BIQ_S_L1] = lowmid_l * self.low_c[BIQ_A1] - out_sample * self.low_c[BIQ_B1]
                + self.low_c[BIQ_S_L2];
            self.low_c[BIQ_S_L2] = lowmid_l * self.low_c[BIQ_A2] - out_sample * self.low_c[BIQ_B2];
            crate::biquad::bound_history::<16>(&mut self.low_c, BIQ_S_L1);
            bass_l = out_sample;
            lowmid_l -= bass_l;
            treble_l = bass_l * bass_gain
                + lowmid_l * lowmid_gain
                + highmid_l * highmid_gain
                + treble_l * treble_gain;
            self.high_liir = self.high_liir * high_coef + treble_l * (1.0 - high_coef);
            highmid_l = self.high_liir;
            treble_l -= highmid_l;
            self.mid_liir = self.mid_liir * mid_coef + highmid_l * (1.0 - mid_coef);
            lowmid_l = self.mid_liir;
            highmid_l -= lowmid_l;
            self.low_liir = self.low_liir * low_coef + lowmid_l * (1.0 - low_coef);
            bass_l = self.low_liir;
            lowmid_l -= bass_l;
            input_sample_l = bass_l * bass_gain
                + lowmid_l * lowmid_gain
                + highmid_l * highmid_gain
                + treble_l * treble_gain;
            let mut treble_r: f64 = input_sample_r;
            out_sample = treble_r * self.high_a[BIQ_A0] + self.high_a[BIQ_S_R1];
            self.high_a[BIQ_S_R1] = treble_r * self.high_a[BIQ_A1]
                - out_sample * self.high_a[BIQ_B1]
                + self.high_a[BIQ_S_R2];
            self.high_a[BIQ_S_R2] =
                treble_r * self.high_a[BIQ_A2] - out_sample * self.high_a[BIQ_B2];
            crate::biquad::bound_history::<16>(&mut self.high_a, BIQ_S_R1);
            let mut highmid_r: f64 = out_sample;
            treble_r -= highmid_r;
            out_sample = highmid_r * self.mid_a[BIQ_A0] + self.mid_a[BIQ_S_R1];
            self.mid_a[BIQ_S_R1] = highmid_r * self.mid_a[BIQ_A1] - out_sample * self.mid_a[BIQ_B1]
                + self.mid_a[BIQ_S_R2];
            self.mid_a[BIQ_S_R2] = highmid_r * self.mid_a[BIQ_A2] - out_sample * self.mid_a[BIQ_B2];
            crate::biquad::bound_history::<16>(&mut self.mid_a, BIQ_S_R1);
            let mut lowmid_r: f64 = out_sample;
            highmid_r -= lowmid_r;
            out_sample = lowmid_r * self.low_a[BIQ_A0] + self.low_a[BIQ_S_R1];
            self.low_a[BIQ_S_R1] = lowmid_r * self.low_a[BIQ_A1] - out_sample * self.low_a[BIQ_B1]
                + self.low_a[BIQ_S_R2];
            self.low_a[BIQ_S_R2] = lowmid_r * self.low_a[BIQ_A2] - out_sample * self.low_a[BIQ_B2];
            crate::biquad::bound_history::<16>(&mut self.low_a, BIQ_S_R1);
            let mut bass_r: f64 = out_sample;
            lowmid_r -= bass_r;
            treble_r = bass_r * bass_gain
                + lowmid_r * lowmid_gain
                + highmid_r * highmid_gain
                + treble_r * treble_gain;
            out_sample = treble_r * self.high_b[BIQ_A0] + self.high_b[BIQ_S_R1];
            self.high_b[BIQ_S_R1] = treble_r * self.high_b[BIQ_A1]
                - out_sample * self.high_b[BIQ_B1]
                + self.high_b[BIQ_S_R2];
            self.high_b[BIQ_S_R2] =
                treble_r * self.high_b[BIQ_A2] - out_sample * self.high_b[BIQ_B2];
            crate::biquad::bound_history::<16>(&mut self.high_b, BIQ_S_R1);
            highmid_r = out_sample;
            treble_r -= highmid_r;
            out_sample = highmid_r * self.mid_b[BIQ_A0] + self.mid_b[BIQ_S_R1];
            self.mid_b[BIQ_S_R1] = highmid_r * self.mid_b[BIQ_A1] - out_sample * self.mid_b[BIQ_B1]
                + self.mid_b[BIQ_S_R2];
            self.mid_b[BIQ_S_R2] = highmid_r * self.mid_b[BIQ_A2] - out_sample * self.mid_b[BIQ_B2];
            crate::biquad::bound_history::<16>(&mut self.mid_b, BIQ_S_R1);
            lowmid_r = out_sample;
            highmid_r -= lowmid_r;
            out_sample = lowmid_r * self.low_b[BIQ_A0] + self.low_b[BIQ_S_R1];
            self.low_b[BIQ_S_R1] = lowmid_r * self.low_b[BIQ_A1] - out_sample * self.low_b[BIQ_B1]
                + self.low_b[BIQ_S_R2];
            self.low_b[BIQ_S_R2] = lowmid_r * self.low_b[BIQ_A2] - out_sample * self.low_b[BIQ_B2];
            crate::biquad::bound_history::<16>(&mut self.low_b, BIQ_S_R1);
            bass_r = out_sample;
            lowmid_r -= bass_r;
            treble_r = bass_r * bass_gain
                + lowmid_r * lowmid_gain
                + highmid_r * highmid_gain
                + treble_r * treble_gain;
            out_sample = treble_r * self.high_c[BIQ_A0] + self.high_c[BIQ_S_R1];
            self.high_c[BIQ_S_R1] = treble_r * self.high_c[BIQ_A1]
                - out_sample * self.high_c[BIQ_B1]
                + self.high_c[BIQ_S_R2];
            self.high_c[BIQ_S_R2] =
                treble_r * self.high_c[BIQ_A2] - out_sample * self.high_c[BIQ_B2];
            crate::biquad::bound_history::<16>(&mut self.high_c, BIQ_S_R1);
            highmid_r = out_sample;
            treble_r -= highmid_r;
            out_sample = highmid_r * self.mid_c[BIQ_A0] + self.mid_c[BIQ_S_R1];
            self.mid_c[BIQ_S_R1] = highmid_r * self.mid_c[BIQ_A1] - out_sample * self.mid_c[BIQ_B1]
                + self.mid_c[BIQ_S_R2];
            self.mid_c[BIQ_S_R2] = highmid_r * self.mid_c[BIQ_A2] - out_sample * self.mid_c[BIQ_B2];
            crate::biquad::bound_history::<16>(&mut self.mid_c, BIQ_S_R1);
            lowmid_r = out_sample;
            highmid_r -= lowmid_r;
            out_sample = lowmid_r * self.low_c[BIQ_A0] + self.low_c[BIQ_S_R1];
            self.low_c[BIQ_S_R1] = lowmid_r * self.low_c[BIQ_A1] - out_sample * self.low_c[BIQ_B1]
                + self.low_c[BIQ_S_R2];
            self.low_c[BIQ_S_R2] = lowmid_r * self.low_c[BIQ_A2] - out_sample * self.low_c[BIQ_B2];
            crate::biquad::bound_history::<16>(&mut self.low_c, BIQ_S_R1);
            bass_r = out_sample;
            lowmid_r -= bass_r;
            treble_r = bass_r * bass_gain
                + lowmid_r * lowmid_gain
                + highmid_r * highmid_gain
                + treble_r * treble_gain;
            self.high_riir = self.high_riir * high_coef + treble_r * (1.0 - high_coef);
            highmid_r = self.high_riir;
            treble_r -= highmid_r;
            self.mid_riir = self.mid_riir * mid_coef + highmid_r * (1.0 - mid_coef);
            lowmid_r = self.mid_riir;
            highmid_r -= lowmid_r;
            self.low_riir = self.low_riir * low_coef + lowmid_r * (1.0 - low_coef);
            bass_r = self.low_riir;
            lowmid_r -= bass_r;
            input_sample_r = bass_r * bass_gain
                + lowmid_r * lowmid_gain
                + highmid_r * highmid_gain
                + treble_r * treble_gain;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
