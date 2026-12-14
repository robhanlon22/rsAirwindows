//! SmoothEQ3 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "SmoothEQ3",
    "rssme3",
    &[
        Parameter::new("High", 0.5),
        Parameter::new("Mid", 0.5),
        Parameter::new("Bass", 0.5),
    ],
);

const BIQ_FREQ: usize = 0;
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
    high_fast: [f64; 11],
    low_fast: [f64; 11],
    high_fast_liir: f64,
    high_fast_riir: f64,
    low_fast_liir: f64,
    low_fast_riir: f64,
    noise: crate::noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_high, control_mid, control_bass] = params;
        let mut treble_gain = (f64::from(control_high) - 0.5) * 2.0;
        treble_gain = 1.0 + treble_gain * f64::abs(treble_gain) * f64::abs(treble_gain);
        let mut mid_gain = (f64::from(control_mid) - 0.5) * 2.0;
        mid_gain = 1.0 + mid_gain * f64::abs(mid_gain) * f64::abs(mid_gain);
        let mut bass_gain = (f64::from(control_bass) - 0.5) * 2.0;
        bass_gain = 1.0 + bass_gain * f64::abs(bass_gain) * f64::abs(bass_gain);
        self.high_fast[BIQ_FREQ] = 4000.0 / sample_rate;
        let mut omega: f64 = 2.0 * std::f64::consts::PI * (4000.0 / sample_rate);
        let mut k: f64 = 2.0 - f64::cos(omega);
        let high_coef: f64 = -f64::sqrt(k * k - 1.0) + k;
        self.low_fast[BIQ_FREQ] = 200.0 / sample_rate;
        omega = 2.0 * std::f64::consts::PI * (200.0 / sample_rate);
        k = 2.0 - f64::cos(omega);
        let low_coef: f64 = -f64::sqrt(k * k - 1.0) + k;
        k = f64::tan(std::f64::consts::PI * self.high_fast[BIQ_FREQ]);
        let mut norm: f64 = 1.0 / (1.0 + k + k * k);
        self.high_fast[BIQ_A0] = k * k * norm;
        self.high_fast[BIQ_A1] = 2.0 * self.high_fast[BIQ_A0];
        self.high_fast[BIQ_A2] = self.high_fast[BIQ_A0];
        self.high_fast[BIQ_B1] = 2.0 * (k * k - 1.0) * norm;
        self.high_fast[BIQ_B2] = (1.0 - k + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.low_fast[BIQ_FREQ]);
        norm = 1.0 / (1.0 + k + k * k);
        self.low_fast[BIQ_A0] = k * k * norm;
        self.low_fast[BIQ_A1] = 2.0 * self.low_fast[BIQ_A0];
        self.low_fast[BIQ_A2] = self.low_fast[BIQ_A0];
        self.low_fast[BIQ_B1] = 2.0 * (k * k - 1.0) * norm;
        self.low_fast[BIQ_B2] = (1.0 - k + k * k) * norm;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut treble_fast_l: f64 = input_sample_l;
            let mut out_sample: f64 =
                treble_fast_l * self.high_fast[BIQ_A0] + self.high_fast[BIQ_S_L1];
            self.high_fast[BIQ_S_L1] = treble_fast_l * self.high_fast[BIQ_A1]
                - out_sample * self.high_fast[BIQ_B1]
                + self.high_fast[BIQ_S_L2];
            self.high_fast[BIQ_S_L2] =
                treble_fast_l * self.high_fast[BIQ_A2] - out_sample * self.high_fast[BIQ_B2];
            let mut mid_fast_l: f64 = out_sample;
            treble_fast_l -= mid_fast_l;
            out_sample = mid_fast_l * self.low_fast[BIQ_A0] + self.low_fast[BIQ_S_L1];
            self.low_fast[BIQ_S_L1] = mid_fast_l * self.low_fast[BIQ_A1]
                - out_sample * self.low_fast[BIQ_B1]
                + self.low_fast[BIQ_S_L2];
            self.low_fast[BIQ_S_L2] =
                mid_fast_l * self.low_fast[BIQ_A2] - out_sample * self.low_fast[BIQ_B2];
            let mut bass_fast_l: f64 = out_sample;
            mid_fast_l -= bass_fast_l;
            treble_fast_l =
                bass_fast_l * bass_gain + mid_fast_l * mid_gain + treble_fast_l * treble_gain;
            self.high_fast_liir =
                self.high_fast_liir * high_coef + treble_fast_l * (1.0 - high_coef);
            mid_fast_l = self.high_fast_liir;
            treble_fast_l -= mid_fast_l;
            self.low_fast_liir = self.low_fast_liir * low_coef + mid_fast_l * (1.0 - low_coef);
            bass_fast_l = self.low_fast_liir;
            mid_fast_l -= bass_fast_l;
            input_sample_l =
                bass_fast_l * bass_gain + mid_fast_l * mid_gain + treble_fast_l * treble_gain;
            let mut treble_fast_r: f64 = input_sample_r;
            out_sample = treble_fast_r * self.high_fast[BIQ_A0] + self.high_fast[BIQ_S_R1];
            self.high_fast[BIQ_S_R1] = treble_fast_r * self.high_fast[BIQ_A1]
                - out_sample * self.high_fast[BIQ_B1]
                + self.high_fast[BIQ_S_R2];
            self.high_fast[BIQ_S_R2] =
                treble_fast_r * self.high_fast[BIQ_A2] - out_sample * self.high_fast[BIQ_B2];
            let mut mid_fast_r: f64 = out_sample;
            treble_fast_r -= mid_fast_r;
            out_sample = mid_fast_r * self.low_fast[BIQ_A0] + self.low_fast[BIQ_S_R1];
            self.low_fast[BIQ_S_R1] = mid_fast_r * self.low_fast[BIQ_A1]
                - out_sample * self.low_fast[BIQ_B1]
                + self.low_fast[BIQ_S_R2];
            self.low_fast[BIQ_S_R2] =
                mid_fast_r * self.low_fast[BIQ_A2] - out_sample * self.low_fast[BIQ_B2];
            let mut bass_fast_r: f64 = out_sample;
            mid_fast_r -= bass_fast_r;
            treble_fast_r =
                bass_fast_r * bass_gain + mid_fast_r * mid_gain + treble_fast_r * treble_gain;
            self.high_fast_riir =
                self.high_fast_riir * high_coef + treble_fast_r * (1.0 - high_coef);
            mid_fast_r = self.high_fast_riir;
            treble_fast_r -= mid_fast_r;
            self.low_fast_riir = self.low_fast_riir * low_coef + mid_fast_r * (1.0 - low_coef);
            bass_fast_r = self.low_fast_riir;
            mid_fast_r -= bass_fast_r;
            input_sample_r =
                bass_fast_r * bass_gain + mid_fast_r * mid_gain + treble_fast_r * treble_gain;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
