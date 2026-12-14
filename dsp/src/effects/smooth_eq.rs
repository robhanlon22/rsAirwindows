//! SmoothEQ · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "SmoothEQ",
    "rssmeq",
    &[
        Parameter::new("High", 0.5),
        Parameter::new("Mid", 0.5),
        Parameter::new("Low", 0.5),
        Parameter::new("XoverH", 0.6),
        Parameter::new("XoverL", 0.4),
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
    bessel_a: [f64; 11],
    bessel_b: [f64; 11],
    bessel_c: [f64; 11],
    bessel_d: [f64; 11],
    bessel_e: [f64; 11],
    bessel_f: [f64; 11],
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
        let &[control_high, control_mid, control_low, control_xover_h, control_xover_l] = params;
        let overallscale = crate::math::scale(sample_rate);
        let treble_gain = f64::from(control_high) * 2.0;
        let mid_gain = f64::from(control_mid) * 2.0;
        let bass_gain = f64::from(control_low) * 2.0;
        self.bessel_a[BIQ_FREQ] =
            f64::powf(f64::from(control_xover_h), 2.0) * (0.25 / overallscale) * 1.9047076123;
        self.bessel_a[BIQ_FREQ] = self.bessel_a[BIQ_FREQ].clamp(0.00025, 0.4999);
        self.bessel_a[BIQ_RESO] = 1.02331395383;
        self.bessel_b[BIQ_FREQ] =
            f64::powf(f64::from(control_xover_h), 2.0) * (0.25 / overallscale) * 1.68916826762;
        self.bessel_b[BIQ_FREQ] = self.bessel_b[BIQ_FREQ].clamp(0.00025, 0.4999);
        self.bessel_b[BIQ_RESO] = 0.611194546878;
        self.bessel_c[BIQ_FREQ] =
            f64::powf(f64::from(control_xover_h), 2.0) * (0.25 / overallscale) * 1.60391912877;
        self.bessel_c[BIQ_FREQ] = self.bessel_c[BIQ_FREQ].clamp(0.00025, 0.4999);
        self.bessel_c[BIQ_RESO] = 0.510317824749;
        self.bessel_d[BIQ_FREQ] =
            f64::powf(f64::from(control_xover_l), 4.0) * (0.25 / overallscale) * 1.9047076123;
        self.bessel_d[BIQ_FREQ] = self.bessel_d[BIQ_FREQ].clamp(0.00025, 0.4999);
        self.bessel_d[BIQ_RESO] = 1.02331395383;
        self.bessel_e[BIQ_FREQ] =
            f64::powf(f64::from(control_xover_l), 4.0) * (0.25 / overallscale) * 1.68916826762;
        self.bessel_e[BIQ_FREQ] = self.bessel_e[BIQ_FREQ].clamp(0.00025, 0.4999);
        self.bessel_e[BIQ_RESO] = 0.611194546878;
        self.bessel_f[BIQ_FREQ] =
            f64::powf(f64::from(control_xover_l), 4.0) * (0.25 / overallscale) * 1.60391912877;
        self.bessel_f[BIQ_FREQ] = self.bessel_f[BIQ_FREQ].clamp(0.00025, 0.4999);
        self.bessel_f[BIQ_RESO] = 0.510317824749;
        let mut k = f64::tan(std::f64::consts::PI * self.bessel_a[BIQ_FREQ]);
        let mut norm: f64 = 1.0 / (1.0 + k / self.bessel_a[BIQ_RESO] + k * k);
        self.bessel_a[BIQ_A0] = k * k * norm;
        self.bessel_a[BIQ_A1] = 2.0 * self.bessel_a[BIQ_A0];
        self.bessel_a[BIQ_A2] = self.bessel_a[BIQ_A0];
        self.bessel_a[BIQ_B1] = 2.0 * (k * k - 1.0) * norm;
        self.bessel_a[BIQ_B2] = (1.0 - k / self.bessel_a[BIQ_RESO] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.bessel_b[BIQ_FREQ]);
        norm = 1.0 / (1.0 + k / self.bessel_b[BIQ_RESO] + k * k);
        self.bessel_b[BIQ_A0] = k * k * norm;
        self.bessel_b[BIQ_A1] = 2.0 * self.bessel_b[BIQ_A0];
        self.bessel_b[BIQ_A2] = self.bessel_b[BIQ_A0];
        self.bessel_b[BIQ_B1] = 2.0 * (k * k - 1.0) * norm;
        self.bessel_b[BIQ_B2] = (1.0 - k / self.bessel_b[BIQ_RESO] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.bessel_c[BIQ_FREQ]);
        norm = 1.0 / (1.0 + k / self.bessel_c[BIQ_RESO] + k * k);
        self.bessel_c[BIQ_A0] = k * k * norm;
        self.bessel_c[BIQ_A1] = 2.0 * self.bessel_c[BIQ_A0];
        self.bessel_c[BIQ_A2] = self.bessel_c[BIQ_A0];
        self.bessel_c[BIQ_B1] = 2.0 * (k * k - 1.0) * norm;
        self.bessel_c[BIQ_B2] = (1.0 - k / self.bessel_c[BIQ_RESO] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.bessel_d[BIQ_FREQ]);
        norm = 1.0 / (1.0 + k / self.bessel_d[BIQ_RESO] + k * k);
        self.bessel_d[BIQ_A0] = k * k * norm;
        self.bessel_d[BIQ_A1] = 2.0 * self.bessel_d[BIQ_A0];
        self.bessel_d[BIQ_A2] = self.bessel_d[BIQ_A0];
        self.bessel_d[BIQ_B1] = 2.0 * (k * k - 1.0) * norm;
        self.bessel_d[BIQ_B2] = (1.0 - k / self.bessel_d[BIQ_RESO] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.bessel_e[BIQ_FREQ]);
        norm = 1.0 / (1.0 + k / self.bessel_e[BIQ_RESO] + k * k);
        self.bessel_e[BIQ_A0] = k * k * norm;
        self.bessel_e[BIQ_A1] = 2.0 * self.bessel_e[BIQ_A0];
        self.bessel_e[BIQ_A2] = self.bessel_e[BIQ_A0];
        self.bessel_e[BIQ_B1] = 2.0 * (k * k - 1.0) * norm;
        self.bessel_e[BIQ_B2] = (1.0 - k / self.bessel_e[BIQ_RESO] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.bessel_f[BIQ_FREQ]);
        norm = 1.0 / (1.0 + k / self.bessel_f[BIQ_RESO] + k * k);
        self.bessel_f[BIQ_A0] = k * k * norm;
        self.bessel_f[BIQ_A1] = 2.0 * self.bessel_f[BIQ_A0];
        self.bessel_f[BIQ_A2] = self.bessel_f[BIQ_A0];
        self.bessel_f[BIQ_B1] = 2.0 * (k * k - 1.0) * norm;
        self.bessel_f[BIQ_B2] = (1.0 - k / self.bessel_f[BIQ_RESO] + k * k) * norm;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut treble_l: f64 = input_sample_l;
            let mut out_sample: f64 = treble_l * self.bessel_a[BIQ_A0] + self.bessel_a[BIQ_S_L1];
            self.bessel_a[BIQ_S_L1] = treble_l * self.bessel_a[BIQ_A1]
                - out_sample * self.bessel_a[BIQ_B1]
                + self.bessel_a[BIQ_S_L2];
            self.bessel_a[BIQ_S_L2] =
                treble_l * self.bessel_a[BIQ_A2] - out_sample * self.bessel_a[BIQ_B2];
            crate::biquad::bound_history::<16>(&mut self.bessel_a, BIQ_S_L1);
            let mut mid_l: f64 = out_sample;
            treble_l -= mid_l;
            out_sample = mid_l * self.bessel_d[BIQ_A0] + self.bessel_d[BIQ_S_L1];
            self.bessel_d[BIQ_S_L1] = mid_l * self.bessel_d[BIQ_A1]
                - out_sample * self.bessel_d[BIQ_B1]
                + self.bessel_d[BIQ_S_L2];
            self.bessel_d[BIQ_S_L2] =
                mid_l * self.bessel_d[BIQ_A2] - out_sample * self.bessel_d[BIQ_B2];
            crate::biquad::bound_history::<16>(&mut self.bessel_d, BIQ_S_L1);
            let mut bass_l: f64 = out_sample;
            mid_l -= bass_l;
            treble_l = bass_l * bass_gain + mid_l * mid_gain + treble_l * treble_gain;
            out_sample = treble_l * self.bessel_b[BIQ_A0] + self.bessel_b[BIQ_S_L1];
            self.bessel_b[BIQ_S_L1] = treble_l * self.bessel_b[BIQ_A1]
                - out_sample * self.bessel_b[BIQ_B1]
                + self.bessel_b[BIQ_S_L2];
            self.bessel_b[BIQ_S_L2] =
                treble_l * self.bessel_b[BIQ_A2] - out_sample * self.bessel_b[BIQ_B2];
            crate::biquad::bound_history::<16>(&mut self.bessel_b, BIQ_S_L1);
            mid_l = out_sample;
            treble_l -= mid_l;
            out_sample = mid_l * self.bessel_e[BIQ_A0] + self.bessel_e[BIQ_S_L1];
            self.bessel_e[BIQ_S_L1] = mid_l * self.bessel_e[BIQ_A1]
                - out_sample * self.bessel_e[BIQ_B1]
                + self.bessel_e[BIQ_S_L2];
            self.bessel_e[BIQ_S_L2] =
                mid_l * self.bessel_e[BIQ_A2] - out_sample * self.bessel_e[BIQ_B2];
            crate::biquad::bound_history::<16>(&mut self.bessel_e, BIQ_S_L1);
            bass_l = out_sample;
            mid_l -= bass_l;
            treble_l = bass_l * bass_gain + mid_l * mid_gain + treble_l * treble_gain;
            out_sample = treble_l * self.bessel_c[BIQ_A0] + self.bessel_c[BIQ_S_L1];
            self.bessel_c[BIQ_S_L1] = treble_l * self.bessel_c[BIQ_A1]
                - out_sample * self.bessel_c[BIQ_B1]
                + self.bessel_c[BIQ_S_L2];
            self.bessel_c[BIQ_S_L2] =
                treble_l * self.bessel_c[BIQ_A2] - out_sample * self.bessel_c[BIQ_B2];
            crate::biquad::bound_history::<16>(&mut self.bessel_c, BIQ_S_L1);
            mid_l = out_sample;
            treble_l -= mid_l;
            out_sample = mid_l * self.bessel_f[BIQ_A0] + self.bessel_f[BIQ_S_L1];
            self.bessel_f[BIQ_S_L1] = mid_l * self.bessel_f[BIQ_A1]
                - out_sample * self.bessel_f[BIQ_B1]
                + self.bessel_f[BIQ_S_L2];
            self.bessel_f[BIQ_S_L2] =
                mid_l * self.bessel_f[BIQ_A2] - out_sample * self.bessel_f[BIQ_B2];
            crate::biquad::bound_history::<16>(&mut self.bessel_f, BIQ_S_L1);
            bass_l = out_sample;
            mid_l -= bass_l;
            input_sample_l = bass_l * bass_gain + mid_l * mid_gain + treble_l * treble_gain;
            let mut treble_r: f64 = input_sample_r;
            out_sample = treble_r * self.bessel_a[BIQ_A0] + self.bessel_a[BIQ_S_R1];
            self.bessel_a[BIQ_S_R1] = treble_r * self.bessel_a[BIQ_A1]
                - out_sample * self.bessel_a[BIQ_B1]
                + self.bessel_a[BIQ_S_R2];
            self.bessel_a[BIQ_S_R2] =
                treble_r * self.bessel_a[BIQ_A2] - out_sample * self.bessel_a[BIQ_B2];
            crate::biquad::bound_history::<16>(&mut self.bessel_a, BIQ_S_R1);
            let mut mid_r: f64 = out_sample;
            treble_r -= mid_r;
            out_sample = mid_r * self.bessel_d[BIQ_A0] + self.bessel_d[BIQ_S_R1];
            self.bessel_d[BIQ_S_R1] = mid_r * self.bessel_d[BIQ_A1]
                - out_sample * self.bessel_d[BIQ_B1]
                + self.bessel_d[BIQ_S_R2];
            self.bessel_d[BIQ_S_R2] =
                mid_r * self.bessel_d[BIQ_A2] - out_sample * self.bessel_d[BIQ_B2];
            crate::biquad::bound_history::<16>(&mut self.bessel_d, BIQ_S_R1);
            let mut bass_r: f64 = out_sample;
            mid_r -= bass_r;
            treble_r = bass_r * bass_gain + mid_r * mid_gain + treble_r * treble_gain;
            out_sample = treble_r * self.bessel_b[BIQ_A0] + self.bessel_b[BIQ_S_R1];
            self.bessel_b[BIQ_S_R1] = treble_r * self.bessel_b[BIQ_A1]
                - out_sample * self.bessel_b[BIQ_B1]
                + self.bessel_b[BIQ_S_R2];
            self.bessel_b[BIQ_S_R2] =
                treble_r * self.bessel_b[BIQ_A2] - out_sample * self.bessel_b[BIQ_B2];
            crate::biquad::bound_history::<16>(&mut self.bessel_b, BIQ_S_R1);
            mid_r = out_sample;
            treble_r -= mid_r;
            out_sample = mid_r * self.bessel_e[BIQ_A0] + self.bessel_e[BIQ_S_R1];
            self.bessel_e[BIQ_S_R1] = mid_r * self.bessel_e[BIQ_A1]
                - out_sample * self.bessel_e[BIQ_B1]
                + self.bessel_e[BIQ_S_R2];
            self.bessel_e[BIQ_S_R2] =
                mid_r * self.bessel_e[BIQ_A2] - out_sample * self.bessel_e[BIQ_B2];
            crate::biquad::bound_history::<16>(&mut self.bessel_e, BIQ_S_R1);
            bass_r = out_sample;
            mid_r -= bass_r;
            treble_r = bass_r * bass_gain + mid_r * mid_gain + treble_r * treble_gain;
            out_sample = treble_r * self.bessel_c[BIQ_A0] + self.bessel_c[BIQ_S_R1];
            self.bessel_c[BIQ_S_R1] = treble_r * self.bessel_c[BIQ_A1]
                - out_sample * self.bessel_c[BIQ_B1]
                + self.bessel_c[BIQ_S_R2];
            self.bessel_c[BIQ_S_R2] =
                treble_r * self.bessel_c[BIQ_A2] - out_sample * self.bessel_c[BIQ_B2];
            crate::biquad::bound_history::<16>(&mut self.bessel_c, BIQ_S_R1);
            mid_r = out_sample;
            treble_r -= mid_r;
            out_sample = mid_r * self.bessel_f[BIQ_A0] + self.bessel_f[BIQ_S_R1];
            self.bessel_f[BIQ_S_R1] = mid_r * self.bessel_f[BIQ_A1]
                - out_sample * self.bessel_f[BIQ_B1]
                + self.bessel_f[BIQ_S_R2];
            self.bessel_f[BIQ_S_R2] =
                mid_r * self.bessel_f[BIQ_A2] - out_sample * self.bessel_f[BIQ_B2];
            crate::biquad::bound_history::<16>(&mut self.bessel_f, BIQ_S_R1);
            bass_r = out_sample;
            mid_r -= bass_r;
            input_sample_r = bass_r * bass_gain + mid_r * mid_gain + treble_r * treble_gain;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
