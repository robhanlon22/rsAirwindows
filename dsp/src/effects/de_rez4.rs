//! DeRez4 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "DeRez4",
    "rsdrz4",
    &[
        Parameter::new("DownRez", 0.618),
        Parameter::new("Bright", 0.618),
        Parameter::new("Bassis", 0.382),
        Parameter::new("Output", 1.0),
    ],
);

const BEZ_HMAL: usize = 0;
const BEZ_HMBL: usize = 1;
const BEZ_HMCL: usize = 2;
const BEZ_HMDL: usize = 3;
const BEZ_LMAL: usize = 4;
const BEZ_LMBL: usize = 5;
const BEZ_LMCL: usize = 6;
const BEZ_LMDL: usize = 7;
const BEZ_HMAR: usize = 8;
const BEZ_HMBR: usize = 9;
const BEZ_HMCR: usize = 10;
const BEZ_HMDR: usize = 11;
const BEZ_H_MCYCLE: usize = 12;
const BEZ_LMAR: usize = 13;
const BEZ_LMBR: usize = 14;
const BEZ_LMCR: usize = 15;
const BEZ_LMDR: usize = 16;
const BEZ_L_MCYCLE: usize = 17;
#[derive(Debug)]
struct State {
    bez_eq: [[f64; 2]; 18],
    point_cycle: f64,
    point_al: f64,
    point_bl: f64,
    point_ar: f64,
    point_br: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            bez_eq: [[0.0; 2]; 18],
            point_cycle: 0.0,
            point_al: 0.0,
            point_bl: 0.0,
            point_ar: 0.0,
            point_br: 0.0,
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
        let &[control_down_rez, control_bright, control_bassis, control_output] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut sderez = f64::powf(f64::from(control_down_rez), 2.0 + overallscale);
        let mut stepped: i32 = 999999;
        if sderez > 1e-06 {
            stepped = (1.0 / sderez) as i32;
        }
        if sderez > 0.0 {
            sderez = 0.99999999 / f64::from(stepped);
        }
        let strim: f64 = 1.0 - sderez * (f64::from(stepped) / (f64::from(stepped) + 1.0));
        let mut bright_derez: f64 =
            (1.0 - f64::powf(f64::from(control_bright), 2.0)) * 4.0 * overallscale;
        stepped = 999999;
        if bright_derez > 1.0 {
            stepped = bright_derez as i32;
            bright_derez = 0.99999999 / f64::from(stepped);
        } else {
            bright_derez = 1.1;
        }
        let bright_trim: f64 =
            1.0 - bright_derez * (f64::from(stepped) / (f64::from(stepped) + 1.0));
        let bass_ref = f64::powf(f64::from(control_bassis), 4.0);
        let mut bassis_derez: f64 = bass_ref * 0.25 / overallscale;
        stepped = 999999;
        if bassis_derez > 1e-06 {
            stepped = (1.0 / bassis_derez) as i32;
        }
        if bassis_derez > 0.0 {
            bassis_derez = 0.99999999 / f64::from(stepped);
        }
        let bassis_trim: f64 =
            1.0 - bassis_derez * (f64::from(stepped) / (f64::from(stepped) + 1.0));
        let output = f64::from(control_output);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            if bright_derez < 1.0 {
                self.bez_eq[BEZ_H_MCYCLE][0] += bright_derez;
                self.bez_eq[BEZ_HMAL][0] += input_sample_l * 0.5 * bright_derez;
                self.bez_eq[BEZ_HMAR][0] += input_sample_r * 0.5 * bright_derez;
                if self.bez_eq[BEZ_H_MCYCLE][0] > bright_trim {
                    self.bez_eq[BEZ_HMDL][0] = self.bez_eq[BEZ_HMCL][0];
                    self.bez_eq[BEZ_HMCL][0] = self.bez_eq[BEZ_HMBL][0];
                    self.bez_eq[BEZ_HMBL][0] =
                        self.bez_eq[BEZ_HMAL][0] * (0.5 - bright_derez * 0.082);
                    self.bez_eq[BEZ_HMAL][0] = 0.0;
                    self.bez_eq[BEZ_HMDR][0] = self.bez_eq[BEZ_HMCR][0];
                    self.bez_eq[BEZ_HMCR][0] = self.bez_eq[BEZ_HMBR][0];
                    self.bez_eq[BEZ_HMBR][0] =
                        self.bez_eq[BEZ_HMAR][0] * (0.5 - bright_derez * 0.082);
                    self.bez_eq[BEZ_HMAR][0] = 0.0;
                    self.bez_eq[BEZ_H_MCYCLE][0] = 0.0;
                }
                let x_: f64 = self.bez_eq[BEZ_H_MCYCLE][0];
                input_sample_l =
                    self.bez_eq[BEZ_HMCL][0] + self.bez_eq[BEZ_HMDL][0] * (1.0 - x_) * (1.0 - x_);
                input_sample_l += self.bez_eq[BEZ_HMCL][0] * 2.0 * (1.0 - x_) * x_
                    + self.bez_eq[BEZ_HMBL][0] * x_ * x_;
                input_sample_l /= bright_trim;
                input_sample_r =
                    self.bez_eq[BEZ_HMCR][0] + self.bez_eq[BEZ_HMDR][0] * (1.0 - x_) * (1.0 - x_);
                input_sample_r += self.bez_eq[BEZ_HMCR][0] * 2.0 * (1.0 - x_) * x_
                    + self.bez_eq[BEZ_HMBR][0] * x_ * x_;
                input_sample_r /= bright_trim;
            }
            if bassis_derez > 0.0 {
                self.bez_eq[BEZ_L_MCYCLE][0] += bassis_derez;
                self.bez_eq[BEZ_LMAL][0] += input_sample_l * bassis_derez;
                self.bez_eq[BEZ_LMAR][0] += input_sample_r * bassis_derez;
                if self.bez_eq[BEZ_L_MCYCLE][0] > bassis_trim {
                    self.bez_eq[BEZ_LMDL][0] = self.bez_eq[BEZ_LMCL][0];
                    self.bez_eq[BEZ_LMCL][0] = self.bez_eq[BEZ_LMBL][0];
                    self.bez_eq[BEZ_LMBL][0] =
                        self.bez_eq[BEZ_LMAL][0] * (0.5 - bassis_derez * 0.082);
                    self.bez_eq[BEZ_LMAL][0] = 0.0;
                    self.bez_eq[BEZ_LMDR][0] = self.bez_eq[BEZ_LMCR][0];
                    self.bez_eq[BEZ_LMCR][0] = self.bez_eq[BEZ_LMBR][0];
                    self.bez_eq[BEZ_LMBR][0] =
                        self.bez_eq[BEZ_LMAR][0] * (0.5 - bassis_derez * 0.082);
                    self.bez_eq[BEZ_LMAR][0] = 0.0;
                    self.bez_eq[BEZ_L_MCYCLE][0] = 0.0;
                }
                let x_: f64 = self.bez_eq[BEZ_L_MCYCLE][0];
                input_sample_l -= (self.bez_eq[BEZ_LMCL][0]
                    + self.bez_eq[BEZ_LMDL][0] * (1.0 - x_) * (1.0 - x_))
                    * 0.5;
                input_sample_l -= (self.bez_eq[BEZ_LMCL][0] * 2.0 * (1.0 - x_) * x_
                    + self.bez_eq[BEZ_LMBL][0] * x_ * x_)
                    * 0.5;
                input_sample_l /= bassis_trim;
                input_sample_r -= (self.bez_eq[BEZ_LMCR][0]
                    + self.bez_eq[BEZ_LMDR][0] * (1.0 - x_) * (1.0 - x_))
                    * 0.5;
                input_sample_r -= (self.bez_eq[BEZ_LMCR][0] * 2.0 * (1.0 - x_) * x_
                    + self.bez_eq[BEZ_LMBR][0] * x_ * x_)
                    * 0.5;
                input_sample_r /= bassis_trim;
            }
            if sderez < 1.0 {
                self.point_cycle += sderez;
                if self.point_cycle > 0.9999999 {
                    self.point_al = self.point_bl;
                    self.point_bl = input_sample_l;
                    self.point_ar = self.point_br;
                    self.point_br = input_sample_r;
                    self.point_cycle = 0.0;
                }
                let x_: f64 = self.point_cycle * strim;
                if sderez > 0.0 {
                    input_sample_l = self.point_al + (self.point_bl - self.point_al) * x_;
                    input_sample_l /= strim;
                    input_sample_r = self.point_ar + (self.point_br - self.point_ar) * x_;
                    input_sample_r /= strim;
                } else {
                    input_sample_l = 0.0;
                    input_sample_r = 0.0;
                }
            }
            if bright_derez < 1.0 {
                self.bez_eq[BEZ_H_MCYCLE][1] += bright_derez;
                self.bez_eq[BEZ_HMAL][1] += input_sample_l * bright_derez;
                self.bez_eq[BEZ_HMAR][1] += input_sample_r * bright_derez;
                if self.bez_eq[BEZ_H_MCYCLE][1] > bright_trim {
                    self.bez_eq[BEZ_HMDL][1] = self.bez_eq[BEZ_HMCL][1];
                    self.bez_eq[BEZ_HMCL][1] = self.bez_eq[BEZ_HMBL][1];
                    self.bez_eq[BEZ_HMBL][1] =
                        self.bez_eq[BEZ_HMAL][1] * (0.5 - bright_derez * 0.082);
                    self.bez_eq[BEZ_HMAL][1] = 0.0;
                    self.bez_eq[BEZ_HMDR][1] = self.bez_eq[BEZ_HMCR][1];
                    self.bez_eq[BEZ_HMCR][1] = self.bez_eq[BEZ_HMBR][1];
                    self.bez_eq[BEZ_HMBR][1] =
                        self.bez_eq[BEZ_HMAR][1] * (0.5 - bright_derez * 0.082);
                    self.bez_eq[BEZ_HMAR][1] = 0.0;
                    self.bez_eq[BEZ_H_MCYCLE][1] = 0.0;
                }
                let x_: f64 = self.bez_eq[BEZ_H_MCYCLE][1];
                input_sample_l =
                    self.bez_eq[BEZ_HMCL][1] + self.bez_eq[BEZ_HMDL][1] * (1.0 - x_) * (1.0 - x_);
                input_sample_l += self.bez_eq[BEZ_HMCL][1] * 2.0 * (1.0 - x_) * x_
                    + self.bez_eq[BEZ_HMBL][1] * x_ * x_;
                input_sample_l /= bright_trim;
                input_sample_r =
                    self.bez_eq[BEZ_HMCR][1] + self.bez_eq[BEZ_HMDR][1] * (1.0 - x_) * (1.0 - x_);
                input_sample_r += self.bez_eq[BEZ_HMCR][1] * 2.0 * (1.0 - x_) * x_
                    + self.bez_eq[BEZ_HMBR][1] * x_ * x_;
                input_sample_r /= bright_trim;
            }
            if bassis_derez > 0.0 {
                self.bez_eq[BEZ_L_MCYCLE][1] += bassis_derez;
                self.bez_eq[BEZ_LMAL][1] += input_sample_l * bassis_derez;
                self.bez_eq[BEZ_LMAR][1] += input_sample_r * bassis_derez;
                if self.bez_eq[BEZ_L_MCYCLE][1] > bassis_trim {
                    self.bez_eq[BEZ_LMDL][1] = self.bez_eq[BEZ_LMCL][1];
                    self.bez_eq[BEZ_LMCL][1] = self.bez_eq[BEZ_LMBL][1];
                    self.bez_eq[BEZ_LMBL][1] =
                        self.bez_eq[BEZ_LMAL][1] * (0.5 - bassis_derez * 0.082);
                    self.bez_eq[BEZ_LMAL][1] = 0.0;
                    self.bez_eq[BEZ_LMDR][1] = self.bez_eq[BEZ_LMCR][1];
                    self.bez_eq[BEZ_LMCR][1] = self.bez_eq[BEZ_LMBR][1];
                    self.bez_eq[BEZ_LMBR][1] =
                        self.bez_eq[BEZ_LMAR][1] * (0.5 - bassis_derez * 0.082);
                    self.bez_eq[BEZ_LMAR][1] = 0.0;
                    self.bez_eq[BEZ_L_MCYCLE][1] = 0.0;
                }
                let x_: f64 = self.bez_eq[BEZ_L_MCYCLE][1];
                input_sample_l -= (self.bez_eq[BEZ_LMCL][1]
                    + self.bez_eq[BEZ_LMDL][1] * (1.0 - x_) * (1.0 - x_))
                    * 0.5;
                input_sample_l -= (self.bez_eq[BEZ_LMCL][1] * 2.0 * (1.0 - x_) * x_
                    + self.bez_eq[BEZ_LMBL][1] * x_ * x_)
                    * 0.5;
                input_sample_l /= bassis_trim;
                input_sample_r -= (self.bez_eq[BEZ_LMCR][1]
                    + self.bez_eq[BEZ_LMDR][1] * (1.0 - x_) * (1.0 - x_))
                    * 0.5;
                input_sample_r -= (self.bez_eq[BEZ_LMCR][1] * 2.0 * (1.0 - x_) * x_
                    + self.bez_eq[BEZ_LMBR][1] * x_ * x_)
                    * 0.5;
                input_sample_r /= bassis_trim;
            }
            if output < 1.0 {
                input_sample_l *= output;
                input_sample_r *= output;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output_decorrelated([input_sample_l, input_sample_r], precision);
        }
    }
}
