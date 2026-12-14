//! BezEQ4 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BezEQ4",
    "rsbze4",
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

const BEZ_HMAL: usize = 0;
const BEZ_HMBL: usize = 1;
const BEZ_HMCL: usize = 2;
const BEZ_HMDL: usize = 3;
const BEZ_MAL: usize = 4;
const BEZ_MBL: usize = 5;
const BEZ_MCL: usize = 6;
const BEZ_MDL: usize = 7;
const BEZ_LMAL: usize = 8;
const BEZ_LMBL: usize = 9;
const BEZ_LMCL: usize = 10;
const BEZ_LMDL: usize = 11;
const BEZ_HMAR: usize = 12;
const BEZ_HMBR: usize = 13;
const BEZ_HMCR: usize = 14;
const BEZ_HMDR: usize = 15;
const BEZ_H_MCYCLE: usize = 16;
const BEZ_MAR: usize = 17;
const BEZ_MBR: usize = 18;
const BEZ_MCR: usize = 19;
const BEZ_MDR: usize = 20;
const BEZ_MCYCLE: usize = 21;
const BEZ_LMAR: usize = 22;
const BEZ_LMBR: usize = 23;
const BEZ_LMCR: usize = 24;
const BEZ_LMDR: usize = 25;
const BEZ_L_MCYCLE: usize = 26;
#[derive(Debug)]
struct State {
    bez_eq: [[f64; 3]; 27],
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            bez_eq: [[0.0; 3]; 27],
            noise: crate::noise::Stereo::default(),
        }
    }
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
        let overallscale = crate::math::scale(sample_rate);
        let high_gain: f64 = (f64::powf(f64::from(control_high) + 0.5, 3.0) + 2.0) * 0.3333333;
        let hmid_gain: f64 = (f64::powf(f64::from(control_h_mid) + 0.5, 3.0) + 2.0) * 0.3333333;
        let lmid_gain: f64 = (f64::powf(f64::from(control_l_mid) + 0.5, 3.0) + 2.0) * 0.3333333;
        let bass_gain: f64 = (f64::powf(f64::from(control_bass) + 0.5, 3.0) + 2.0) * 0.3333333;
        let treble_ref = f64::from(control_high_f) - 0.3;
        let highmid_ref = f64::from(control_h_mid_f) - 0.5;
        let lowmid_ref = f64::from(control_l_mid_f) - 0.7;
        let bass_ref = f64::from(control_bass_f) - 0.9;
        let mut h_mderez: f64 = 0.75 + treble_ref * 0.25;
        let mut l_mderez: f64 = 0.25 + bass_ref * 0.25;
        let mut mderez: f64 = (h_mderez + l_mderez + highmid_ref + lowmid_ref) * 0.25;
        h_mderez /= overallscale;
        mderez /= overallscale;
        l_mderez /= overallscale;
        if h_mderez > 1.0 {
            h_mderez = 1.0;
        }
        let mut stepped: i32 = 999999;
        if h_mderez > 1e-06 {
            stepped = (1.0 / h_mderez) as i32;
        }
        h_mderez = 0.99999999 / f64::from(stepped);
        let h_mtrim: f64 = 1.0 - h_mderez * (f64::from(stepped) / (f64::from(stepped) + 1.0));
        stepped = 999999;
        if mderez > 1e-06 {
            stepped = (1.0 / mderez) as i32;
        }
        mderez = 0.99999999 / f64::from(stepped);
        let mtrim: f64 = 1.0 - mderez * (f64::from(stepped) / (f64::from(stepped) + 1.0));
        stepped = 999999;
        if l_mderez > 1e-06 {
            stepped = (1.0 / l_mderez) as i32;
        }
        l_mderez = 0.99999999 / f64::from(stepped);
        let l_mtrim: f64 = 1.0 - l_mderez * (f64::from(stepped) / (f64::from(stepped) + 1.0));
        let high_q: f64 = 0.84 + (highmid_ref - treble_ref) * 0.1666666;
        let mid_q: f64 = 0.84 + (lowmid_ref - highmid_ref) * 0.1666666;
        let low_q: f64 = 0.84 + (bass_ref - lowmid_ref) * 0.1666666;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            {
                let mut p: i32 = 0;
                while p < 3 {
                    let mut high_l: f64 = input_sample_l;
                    let mut high_r: f64 = input_sample_r;
                    self.bez_eq[BEZ_H_MCYCLE][p as usize] += h_mderez;
                    self.bez_eq[BEZ_HMAL][p as usize] += high_l * h_mderez;
                    self.bez_eq[BEZ_HMAR][p as usize] += high_r * h_mderez;
                    if self.bez_eq[BEZ_H_MCYCLE][p as usize] > h_mtrim {
                        self.bez_eq[BEZ_HMDL][p as usize] = self.bez_eq[BEZ_HMCL][p as usize];
                        self.bez_eq[BEZ_HMCL][p as usize] = self.bez_eq[BEZ_HMBL][p as usize];
                        self.bez_eq[BEZ_HMBL][p as usize] =
                            self.bez_eq[BEZ_HMAL][p as usize] * (0.5 - h_mderez * 0.082);
                        self.bez_eq[BEZ_HMAL][p as usize] = 0.0;
                        self.bez_eq[BEZ_H_MCYCLE][p as usize] = 0.0;
                        self.bez_eq[BEZ_HMDR][p as usize] = self.bez_eq[BEZ_HMCR][p as usize];
                        self.bez_eq[BEZ_HMCR][p as usize] = self.bez_eq[BEZ_HMBR][p as usize];
                        self.bez_eq[BEZ_HMBR][p as usize] =
                            self.bez_eq[BEZ_HMAR][p as usize] * (0.5 - h_mderez * 0.082);
                        self.bez_eq[BEZ_HMAR][p as usize] = 0.0;
                        self.bez_eq[BEZ_H_MCYCLE][p as usize] = 0.0;
                    }
                    let mut x_: f64 = self.bez_eq[BEZ_H_MCYCLE][p as usize];
                    let mut hmid_l: f64 = self.bez_eq[BEZ_HMCL][p as usize]
                        + self.bez_eq[BEZ_HMDL][p as usize] * (1.0 - x_) * (1.0 - x_);
                    hmid_l += self.bez_eq[BEZ_HMCL][p as usize] * 2.0 * (1.0 - x_) * x_
                        + self.bez_eq[BEZ_HMBL][p as usize] * x_ * x_;
                    hmid_l *= high_q;
                    high_l -= hmid_l;
                    let mut hmid_r: f64 = self.bez_eq[BEZ_HMCR][p as usize]
                        + self.bez_eq[BEZ_HMDR][p as usize] * (1.0 - x_) * (1.0 - x_);
                    hmid_r += self.bez_eq[BEZ_HMCR][p as usize] * 2.0 * (1.0 - x_) * x_
                        + self.bez_eq[BEZ_HMBR][p as usize] * x_ * x_;
                    hmid_r *= high_q;
                    high_r -= hmid_r;
                    self.bez_eq[BEZ_MCYCLE][p as usize] += mderez;
                    self.bez_eq[BEZ_MAL][p as usize] += hmid_l * mderez;
                    self.bez_eq[BEZ_MAR][p as usize] += hmid_r * mderez;
                    if self.bez_eq[BEZ_MCYCLE][p as usize] > mtrim {
                        self.bez_eq[BEZ_MDL][p as usize] = self.bez_eq[BEZ_MCL][p as usize];
                        self.bez_eq[BEZ_MCL][p as usize] = self.bez_eq[BEZ_MBL][p as usize];
                        self.bez_eq[BEZ_MBL][p as usize] =
                            self.bez_eq[BEZ_MAL][p as usize] * (0.5 - mderez * 0.082);
                        self.bez_eq[BEZ_MAL][p as usize] = 0.0;
                        self.bez_eq[BEZ_MCYCLE][p as usize] = 0.0;
                        self.bez_eq[BEZ_MDR][p as usize] = self.bez_eq[BEZ_MCR][p as usize];
                        self.bez_eq[BEZ_MCR][p as usize] = self.bez_eq[BEZ_MBR][p as usize];
                        self.bez_eq[BEZ_MBR][p as usize] =
                            self.bez_eq[BEZ_MAR][p as usize] * (0.5 - mderez * 0.082);
                        self.bez_eq[BEZ_MAR][p as usize] = 0.0;
                        self.bez_eq[BEZ_MCYCLE][p as usize] = 0.0;
                    }
                    x_ = self.bez_eq[BEZ_MCYCLE][p as usize];
                    let mut lmid_l: f64 = self.bez_eq[BEZ_MCL][p as usize]
                        + self.bez_eq[BEZ_MDL][p as usize] * (1.0 - x_) * (1.0 - x_);
                    lmid_l += self.bez_eq[BEZ_MCL][p as usize] * 2.0 * (1.0 - x_) * x_
                        + self.bez_eq[BEZ_MBL][p as usize] * x_ * x_;
                    lmid_l *= mid_q;
                    hmid_l -= lmid_l;
                    let mut lmid_r: f64 = self.bez_eq[BEZ_MCR][p as usize]
                        + self.bez_eq[BEZ_MDR][p as usize] * (1.0 - x_) * (1.0 - x_);
                    lmid_r += self.bez_eq[BEZ_MCR][p as usize] * 2.0 * (1.0 - x_) * x_
                        + self.bez_eq[BEZ_MBR][p as usize] * x_ * x_;
                    lmid_r *= mid_q;
                    hmid_r -= lmid_r;
                    self.bez_eq[BEZ_L_MCYCLE][p as usize] += l_mderez;
                    self.bez_eq[BEZ_LMAL][p as usize] += lmid_l * l_mderez;
                    self.bez_eq[BEZ_LMAR][p as usize] += lmid_r * l_mderez;
                    if self.bez_eq[BEZ_L_MCYCLE][p as usize] > l_mtrim {
                        self.bez_eq[BEZ_LMDL][p as usize] = self.bez_eq[BEZ_LMCL][p as usize];
                        self.bez_eq[BEZ_LMCL][p as usize] = self.bez_eq[BEZ_LMBL][p as usize];
                        self.bez_eq[BEZ_LMBL][p as usize] =
                            self.bez_eq[BEZ_LMAL][p as usize] * (0.5 - l_mderez * 0.082);
                        self.bez_eq[BEZ_LMAL][p as usize] = 0.0;
                        self.bez_eq[BEZ_L_MCYCLE][p as usize] = 0.0;
                        self.bez_eq[BEZ_LMDR][p as usize] = self.bez_eq[BEZ_LMCR][p as usize];
                        self.bez_eq[BEZ_LMCR][p as usize] = self.bez_eq[BEZ_LMBR][p as usize];
                        self.bez_eq[BEZ_LMBR][p as usize] =
                            self.bez_eq[BEZ_LMAR][p as usize] * (0.5 - l_mderez * 0.082);
                        self.bez_eq[BEZ_LMAR][p as usize] = 0.0;
                        self.bez_eq[BEZ_L_MCYCLE][p as usize] = 0.0;
                    }
                    x_ = self.bez_eq[BEZ_L_MCYCLE][p as usize];
                    let mut bass_l: f64 = self.bez_eq[BEZ_LMCL][p as usize]
                        + self.bez_eq[BEZ_LMDL][p as usize] * (1.0 - x_) * (1.0 - x_);
                    bass_l += self.bez_eq[BEZ_LMCL][p as usize] * 2.0 * (1.0 - x_) * x_
                        + self.bez_eq[BEZ_LMBL][p as usize] * x_ * x_;
                    bass_l *= low_q;
                    lmid_l -= bass_l;
                    let mut bass_r: f64 = self.bez_eq[BEZ_LMCR][p as usize]
                        + self.bez_eq[BEZ_LMDR][p as usize] * (1.0 - x_) * (1.0 - x_);
                    bass_r += self.bez_eq[BEZ_LMCR][p as usize] * 2.0 * (1.0 - x_) * x_
                        + self.bez_eq[BEZ_LMBR][p as usize] * x_ * x_;
                    bass_r *= low_q;
                    lmid_r -= bass_r;
                    input_sample_l = high_l * high_gain
                        + hmid_l * hmid_gain
                        + lmid_l * lmid_gain
                        + bass_l * bass_gain;
                    input_sample_r = high_r * high_gain
                        + hmid_r * hmid_gain
                        + lmid_r * lmid_gain
                        + bass_r * bass_gain;
                    p += 1;
                }
            }
            [*left_sample, *right_sample] = self
                .noise
                .output_decorrelated([input_sample_l, input_sample_r], precision);
        }
    }
}
