//! Console7Buss · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Console7Buss", "rsconr", &[Parameter::new("Master", 1.0)]);

#[derive(Debug)]
struct State {
    gainchase: f64,
    chasespeed: f64,
    biquad_a: [f64; 15],
    biquad_b: [f64; 15],
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            gainchase: -1.0,
            chasespeed: 64.0,
            biquad_a: [0.0; 15],
            biquad_b: [0.0; 15],
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_master] = params;
        let sample_frames = left.len() as i32;
        let inputgain = f64::from(control_master) * 1.03;
        if self.gainchase != inputgain {
            self.chasespeed *= 2.0;
        }
        if self.chasespeed > f64::from(sample_frames) {
            self.chasespeed = f64::from(sample_frames);
        }
        if self.gainchase < 0.0 {
            self.gainchase = inputgain;
        }
        self.biquad_b[0] = {
            self.biquad_a[0] = 20000.0 / sample_rate;
            self.biquad_a[0]
        };
        self.biquad_a[1] = 0.6180339887498949;
        self.biquad_b[1] = 0.5;
        let mut k = f64::tan(std::f64::consts::PI * self.biquad_a[0]);
        let mut norm: f64 = 1.0 / (1.0 + k / self.biquad_a[1] + k * k);
        self.biquad_a[2] = k * k * norm;
        self.biquad_a[3] = 2.0 * self.biquad_a[2];
        self.biquad_a[4] = self.biquad_a[2];
        self.biquad_a[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_a[6] = (1.0 - k / self.biquad_a[1] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.biquad_a[0]);
        norm = 1.0 / (1.0 + k / self.biquad_b[1] + k * k);
        self.biquad_b[2] = k * k * norm;
        self.biquad_b[3] = 2.0 * self.biquad_b[2];
        self.biquad_b[4] = self.biquad_b[2];
        self.biquad_b[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_b[6] = (1.0 - k / self.biquad_b[1] + k * k) * norm;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut out_sample_l: f64 = self.biquad_a[2] * input_sample_l
                + self.biquad_a[3] * self.biquad_a[7]
                + self.biquad_a[4] * self.biquad_a[8]
                - self.biquad_a[5] * self.biquad_a[9]
                - self.biquad_a[6] * self.biquad_a[10];
            self.biquad_a[8] = self.biquad_a[7];
            self.biquad_a[7] = input_sample_l;
            input_sample_l = out_sample_l;
            self.biquad_a[10] = self.biquad_a[9];
            self.biquad_a[9] = input_sample_l;
            let mut out_sample_r: f64 = self.biquad_a[2] * input_sample_r
                + self.biquad_a[3] * self.biquad_a[11]
                + self.biquad_a[4] * self.biquad_a[12]
                - self.biquad_a[5] * self.biquad_a[13]
                - self.biquad_a[6] * self.biquad_a[14];
            self.biquad_a[12] = self.biquad_a[11];
            self.biquad_a[11] = input_sample_r;
            input_sample_r = out_sample_r;
            self.biquad_a[14] = self.biquad_a[13];
            self.biquad_a[13] = input_sample_r;
            self.chasespeed *= 0.9999;
            self.chasespeed -= 0.01;
            if self.chasespeed < 64.0 {
                self.chasespeed = 64.0;
            }
            self.gainchase =
                (self.gainchase * self.chasespeed + inputgain) / (self.chasespeed + 1.0);
            if 1.0 != self.gainchase {
                input_sample_l *= f64::sqrt(self.gainchase);
                input_sample_r *= f64::sqrt(self.gainchase);
            }
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_l = f64::asin(input_sample_l * f64::abs(input_sample_l))
                / (if f64::abs(input_sample_l) == 0.0 {
                    1.0
                } else {
                    f64::abs(input_sample_l)
                })
                * 0.6180339887498949
                + f64::asin(input_sample_l) * 0.381966011250105;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            input_sample_r = f64::asin(input_sample_r * f64::abs(input_sample_r))
                / (if f64::abs(input_sample_r) == 0.0 {
                    1.0
                } else {
                    f64::abs(input_sample_r)
                })
                * 0.6180339887498949
                + f64::asin(input_sample_r) * 0.381966011250105;
            out_sample_l = self.biquad_b[2] * input_sample_l
                + self.biquad_b[3] * self.biquad_b[7]
                + self.biquad_b[4] * self.biquad_b[8]
                - self.biquad_b[5] * self.biquad_b[9]
                - self.biquad_b[6] * self.biquad_b[10];
            self.biquad_b[8] = self.biquad_b[7];
            self.biquad_b[7] = input_sample_l;
            input_sample_l = out_sample_l;
            self.biquad_b[10] = self.biquad_b[9];
            self.biquad_b[9] = input_sample_l;
            out_sample_r = self.biquad_b[2] * input_sample_r
                + self.biquad_b[3] * self.biquad_b[11]
                + self.biquad_b[4] * self.biquad_b[12]
                - self.biquad_b[5] * self.biquad_b[13]
                - self.biquad_b[6] * self.biquad_b[14];
            self.biquad_b[12] = self.biquad_b[11];
            self.biquad_b[11] = input_sample_r;
            input_sample_r = out_sample_r;
            self.biquad_b[14] = self.biquad_b[13];
            self.biquad_b[13] = input_sample_r;
            if 1.0 != self.gainchase {
                input_sample_l *= f64::sqrt(self.gainchase);
                input_sample_r *= f64::sqrt(self.gainchase);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
