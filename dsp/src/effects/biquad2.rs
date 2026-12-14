//! Biquad2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Biquad2",
    "rsbiqe",
    &[
        Parameter::new("Type", 1.0).curve(crate::biquad::filter_type),
        Parameter::new("Freq", 0.5).curve(|x| x * x * 0.9999 + 0.0001),
        Parameter::new("Q", 0.5).curve(|x| x * x * 49.99 + 0.01),
        Parameter::new("Output", 1.0),
        Parameter::new("Inv/Wet", 1.0).linear(-1.0, 1.0),
    ],
);

#[derive(Debug)]
struct State {
    biquad: [f64; 15],
    b_l: [f64; 11],
    b_r: [f64; 11],
    f: [f64; 11],
    frequencychase: f64,
    resonancechase: f64,
    outputchase: f64,
    wetchase: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            biquad: [0.0; 15],
            b_l: [0.0; 11],
            b_r: [0.0; 11],
            f: [0.0; 11],
            frequencychase: 0.0015,
            resonancechase: 0.001,
            outputchase: 1.0,
            wetchase: 1.0,
            noise: crate::noise::Stereo::default(),
        }
    }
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
        let &[control_type_val, control_freq, control_q, control_output, control_inv_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let type_val: i32 = crate::biquad::filter_type(f64::from(control_type_val)) as i32;
        let mut average: f64 = f64::from(control_freq * control_freq);
        let mut frequencytarget: f64 = average * 0.39;
        frequencytarget /= overallscale;
        if frequencytarget < 0.0015 / overallscale {
            frequencytarget = 0.0015 / overallscale;
        }
        let mut resonancetarget: f64 = f64::from(control_q * control_q) * 49.99 + 0.01;
        if resonancetarget < 1.0 {
            resonancetarget = 1.0;
        }
        let mut outputtarget = f64::from(control_output);
        if type_val < 3 {
            outputtarget /= f64::sqrt(resonancetarget);
        }
        let wettarget = f64::from(control_inv_wet) * 2.0 - 1.0;
        let mut k = f64::tan(std::f64::consts::PI * self.biquad[0]);
        let mut norm: f64 = 1.0 / (1.0 + k / self.biquad[1] + k * k);
        average = (1.0 - average) * 10.0;
        if type_val == 1 || type_val == 3 {
            average = 1.0;
        }
        let mut gain: f64 = average;
        if gain > 1.0 {
            self.f[0] = 1.0;
            gain -= 1.0;
        } else {
            self.f[0] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f[1] = 1.0;
            gain -= 1.0;
        } else {
            self.f[1] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f[2] = 1.0;
            gain -= 1.0;
        } else {
            self.f[2] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f[3] = 1.0;
            gain -= 1.0;
        } else {
            self.f[3] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f[4] = 1.0;
            gain -= 1.0;
        } else {
            self.f[4] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f[5] = 1.0;
            gain -= 1.0;
        } else {
            self.f[5] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f[6] = 1.0;
            gain -= 1.0;
        } else {
            self.f[6] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f[7] = 1.0;
            gain -= 1.0;
        } else {
            self.f[7] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f[8] = 1.0;
            gain -= 1.0;
        } else {
            self.f[8] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f[9] = 1.0;
        } else {
            self.f[9] = gain;
        }
        if average < 1.0 {
            average = 1.0;
        }
        self.f[0] /= average;
        self.f[1] /= average;
        self.f[2] /= average;
        self.f[3] /= average;
        self.f[4] /= average;
        self.f[5] /= average;
        self.f[6] /= average;
        self.f[7] /= average;
        self.f[8] /= average;
        self.f[9] /= average;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            let mut chasespeed: f64 = 50000.0;
            if self.frequencychase < frequencytarget {
                chasespeed = 500000.0;
            }
            chasespeed /= self.resonancechase;
            chasespeed *= overallscale;
            self.frequencychase =
                (self.frequencychase * chasespeed + frequencytarget) / (chasespeed + 1.0);
            let fasterchase: f64 = 1000.0 * overallscale;
            self.resonancechase =
                (self.resonancechase * fasterchase + resonancetarget) / (fasterchase + 1.0);
            self.outputchase =
                (self.outputchase * fasterchase + outputtarget) / (fasterchase + 1.0);
            self.wetchase = (self.wetchase * fasterchase + wettarget) / (fasterchase + 1.0);
            if self.biquad[0] != self.frequencychase {
                self.biquad[0] = self.frequencychase;
                k = f64::tan(std::f64::consts::PI * self.biquad[0]);
            }
            if self.biquad[1] != self.resonancechase {
                self.biquad[1] = self.resonancechase;
                norm = 1.0 / (1.0 + k / self.biquad[1] + k * k);
            }
            if type_val == 1 {
                self.biquad[2] = k * k * norm;
                self.biquad[3] = 2.0 * self.biquad[2];
                self.biquad[4] = self.biquad[2];
                self.biquad[5] = 2.0 * (k * k - 1.0) * norm;
            }
            if type_val == 2 {
                self.biquad[2] = norm;
                self.biquad[3] = -2.0 * self.biquad[2];
                self.biquad[4] = self.biquad[2];
                self.biquad[5] = 2.0 * (k * k - 1.0) * norm;
            }
            if type_val == 3 {
                self.biquad[2] = k / self.biquad[1] * norm;
                self.biquad[3] = 0.0;
                self.biquad[4] = -self.biquad[2];
                self.biquad[5] = 2.0 * (k * k - 1.0) * norm;
            }
            if type_val == 4 {
                self.biquad[2] = (1.0 + k * k) * norm;
                self.biquad[3] = 2.0 * (k * k - 1.0) * norm;
                self.biquad[4] = self.biquad[2];
                self.biquad[5] = self.biquad[3];
            }
            self.biquad[6] = (1.0 - k / self.biquad[1] + k * k) * norm;
            input_sample_l = f64::sin(input_sample_l);
            input_sample_r = f64::sin(input_sample_r);
            let out_sample_l: f64 = self.biquad[2] * input_sample_l
                + self.biquad[3] * self.biquad[7]
                + self.biquad[4] * self.biquad[8]
                - self.biquad[5] * self.biquad[9]
                - self.biquad[6] * self.biquad[10];
            self.biquad[8] = self.biquad[7];
            self.biquad[7] = input_sample_l;
            input_sample_l = out_sample_l;
            self.biquad[10] = self.biquad[9];
            self.biquad[9] = input_sample_l;
            let out_sample_r: f64 = self.biquad[2] * input_sample_r
                + self.biquad[3] * self.biquad[11]
                + self.biquad[4] * self.biquad[12]
                - self.biquad[5] * self.biquad[13]
                - self.biquad[6] * self.biquad[14];
            self.biquad[12] = self.biquad[11];
            self.biquad[11] = input_sample_r;
            input_sample_r = out_sample_r;
            self.biquad[14] = self.biquad[13];
            self.biquad[13] = input_sample_r;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            self.b_l[9] = self.b_l[8];
            self.b_l[8] = self.b_l[7];
            self.b_l[7] = self.b_l[6];
            self.b_l[6] = self.b_l[5];
            self.b_l[5] = self.b_l[4];
            self.b_l[4] = self.b_l[3];
            self.b_l[3] = self.b_l[2];
            self.b_l[2] = self.b_l[1];
            self.b_l[1] = self.b_l[0];
            self.b_l[0] = input_sample_l;
            self.b_r[9] = self.b_r[8];
            self.b_r[8] = self.b_r[7];
            self.b_r[7] = self.b_r[6];
            self.b_r[6] = self.b_r[5];
            self.b_r[5] = self.b_r[4];
            self.b_r[4] = self.b_r[3];
            self.b_r[3] = self.b_r[2];
            self.b_r[2] = self.b_r[1];
            self.b_r[1] = self.b_r[0];
            self.b_r[0] = input_sample_r;
            input_sample_l *= self.f[0];
            input_sample_l += self.b_l[1] * self.f[1];
            input_sample_l += self.b_l[2] * self.f[2];
            input_sample_l += self.b_l[3] * self.f[3];
            input_sample_l += self.b_l[4] * self.f[4];
            input_sample_l += self.b_l[5] * self.f[5];
            input_sample_l += self.b_l[6] * self.f[6];
            input_sample_l += self.b_l[7] * self.f[7];
            input_sample_l += self.b_l[8] * self.f[8];
            input_sample_l += self.b_l[9] * self.f[9];
            input_sample_r *= self.f[0];
            input_sample_r += self.b_r[1] * self.f[1];
            input_sample_r += self.b_r[2] * self.f[2];
            input_sample_r += self.b_r[3] * self.f[3];
            input_sample_r += self.b_r[4] * self.f[4];
            input_sample_r += self.b_r[5] * self.f[5];
            input_sample_r += self.b_r[6] * self.f[6];
            input_sample_r += self.b_r[7] * self.f[7];
            input_sample_r += self.b_r[8] * self.f[8];
            input_sample_r += self.b_r[9] * self.f[9];
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            input_sample_l = f64::asin(input_sample_l);
            input_sample_r = f64::asin(input_sample_r);
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            if self.outputchase < 1.0 {
                input_sample_l *= self.outputchase;
                input_sample_r *= self.outputchase;
            }
            if self.wetchase < 1.0 {
                input_sample_l =
                    input_sample_l * self.wetchase + dry_sample_l * (1.0 - f64::abs(self.wetchase));
                input_sample_r =
                    input_sample_r * self.wetchase + dry_sample_r * (1.0 - f64::abs(self.wetchase));
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
