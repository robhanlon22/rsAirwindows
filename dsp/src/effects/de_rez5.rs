//! DeRez5 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "DeRez5",
    "rsdrz5",
    &[
        Parameter::new("Derez", 1.0),
        Parameter::new("Trim", 1.0),
        Parameter::new("Square", 0.0),
        Parameter::new("Bright", 1.0),
        Parameter::new("Bassis", 0.0),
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
    point_cycle_l: f64,
    point_al: f64,
    point_bl: f64,
    s_derez_l: f64,
    point_cycle_r: f64,
    point_ar: f64,
    point_br: f64,
    s_derez_r: f64,
    last_sample_l: f64,
    direction_count_l: f64,
    last_sample_r: f64,
    direction_count_r: f64,
    going_up_l: bool,
    going_up_r: bool,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            bez_eq: [[0.0; 2]; 18],
            point_cycle_l: 0.0,
            point_al: 0.0,
            point_bl: 0.0,
            s_derez_l: 1.0,
            point_cycle_r: 0.0,
            point_ar: 0.0,
            point_br: 0.0,
            s_derez_r: 1.0,
            last_sample_l: 0.0,
            direction_count_l: 1.0,
            last_sample_r: 0.0,
            direction_count_r: 1.0,
            going_up_l: false,
            going_up_r: false,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<6> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_derez, control_trim, control_square, control_bright, control_bassis, control_output] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let apply_derez: f64 = 1.0 - f64::powf(f64::from(control_derez), 2.0 + overallscale);
        let trim_derez: f64 = (1.0 - f64::from(control_trim)) * 16.0 * overallscale;
        let square: f64 = 1.0 - f64::powf(f64::from(control_square), 3.0);
        let mut bright_bez: f64 =
            (1.0 - f64::powf(f64::from(control_bright), 2.0)) * 4.0 * overallscale;
        let mut stepped: i32 = 999999;
        if bright_bez > 1.0 {
            stepped = bright_bez as i32;
            bright_bez = 0.99999999 / f64::from(stepped);
        } else {
            bright_bez = 1.1;
        }
        let bright_trim: f64 = 1.0 - bright_bez * (f64::from(stepped) / (f64::from(stepped) + 1.0));
        let bass_ref = f64::powf(f64::from(control_bassis), 4.0);
        let mut bassis_bez: f64 = bass_ref * 0.25 / overallscale;
        stepped = 999999;
        if bassis_bez > 1e-06 {
            stepped = (1.0 / bassis_bez) as i32;
        }
        if bassis_bez > 0.0 {
            bassis_bez = 0.99999999 / f64::from(stepped);
        }
        let bassis_trim: f64 = 1.0 - bassis_bez * (f64::from(stepped) / (f64::from(stepped) + 1.0));
        let output = f64::from(control_output);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            if i32::from(input_sample_l > self.last_sample_l) == i32::from(self.going_up_l) {
                self.direction_count_l += apply_derez + trim_derez;
            } else {
                self.direction_count_l = trim_derez + 1.0;
            }
            self.going_up_l = input_sample_l > self.last_sample_l;
            self.last_sample_l = input_sample_l;
            if i32::from(input_sample_r > self.last_sample_r) == i32::from(self.going_up_r) {
                self.direction_count_r += apply_derez + trim_derez;
            } else {
                self.direction_count_r = trim_derez + 1.0;
            }
            self.going_up_r = input_sample_r > self.last_sample_r;
            self.last_sample_r = input_sample_r;
            if bright_bez < 1.0 {
                self.bez_eq[BEZ_H_MCYCLE][0] += bright_bez;
                self.bez_eq[BEZ_HMAL][0] += input_sample_l * 0.5 * bright_bez;
                self.bez_eq[BEZ_HMAR][0] += input_sample_r * 0.5 * bright_bez;
                if self.bez_eq[BEZ_H_MCYCLE][0] > bright_trim {
                    self.bez_eq[BEZ_HMDL][0] = self.bez_eq[BEZ_HMCL][0];
                    self.bez_eq[BEZ_HMCL][0] = self.bez_eq[BEZ_HMBL][0];
                    self.bez_eq[BEZ_HMBL][0] =
                        self.bez_eq[BEZ_HMAL][0] * (0.5 - bright_bez * 0.082);
                    self.bez_eq[BEZ_HMAL][0] = 0.0;
                    self.bez_eq[BEZ_HMDR][0] = self.bez_eq[BEZ_HMCR][0];
                    self.bez_eq[BEZ_HMCR][0] = self.bez_eq[BEZ_HMBR][0];
                    self.bez_eq[BEZ_HMBR][0] =
                        self.bez_eq[BEZ_HMAR][0] * (0.5 - bright_bez * 0.082);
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
            if bassis_bez > 0.0 {
                self.bez_eq[BEZ_L_MCYCLE][0] += bassis_bez;
                self.bez_eq[BEZ_LMAL][0] += input_sample_l * bassis_bez;
                self.bez_eq[BEZ_LMAR][0] += input_sample_r * bassis_bez;
                if self.bez_eq[BEZ_L_MCYCLE][0] > bassis_trim {
                    self.bez_eq[BEZ_LMDL][0] = self.bez_eq[BEZ_LMCL][0];
                    self.bez_eq[BEZ_LMCL][0] = self.bez_eq[BEZ_LMBL][0];
                    self.bez_eq[BEZ_LMBL][0] =
                        self.bez_eq[BEZ_LMAL][0] * (0.5 - bassis_bez * 0.082);
                    self.bez_eq[BEZ_LMAL][0] = 0.0;
                    self.bez_eq[BEZ_LMDR][0] = self.bez_eq[BEZ_LMCR][0];
                    self.bez_eq[BEZ_LMCR][0] = self.bez_eq[BEZ_LMBR][0];
                    self.bez_eq[BEZ_LMBR][0] =
                        self.bez_eq[BEZ_LMAR][0] * (0.5 - bassis_bez * 0.082);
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
            if apply_derez + trim_derez > 0.0 {
                self.point_cycle_l += self.s_derez_l;
                if self.point_cycle_l > 0.9999999 {
                    self.point_al = self.point_bl;
                    self.point_bl = input_sample_l;
                    self.point_cycle_l = 0.0;
                    stepped = 999999;
                    if apply_derez < 0.999999 {
                        stepped = (1.0 / (1.0 - apply_derez)) as i32;
                    }
                    if f64::from(stepped) > self.direction_count_l {
                        stepped = self.direction_count_l as i32;
                    }
                    if stepped < 1 {
                        stepped = 1;
                    }
                    self.s_derez_l = 0.99999999 / f64::from(stepped);
                }
                let mut x_: f64 = self.point_cycle_l * square;
                if self.s_derez_l > 0.0 {
                    input_sample_l = self.point_al + (self.point_bl - self.point_al) * x_;
                } else {
                    input_sample_l = 0.0;
                }
                self.point_cycle_r += self.s_derez_r;
                if self.point_cycle_r > 0.9999999 {
                    self.point_ar = self.point_br;
                    self.point_br = input_sample_r;
                    self.point_cycle_r = 0.0;
                    stepped = 999999;
                    if apply_derez < 0.999999 {
                        stepped = (1.0 / (1.0 - apply_derez)) as i32;
                    }
                    if f64::from(stepped) > self.direction_count_r {
                        stepped = self.direction_count_r as i32;
                    }
                    if stepped < 1 {
                        stepped = 1;
                    }
                    self.s_derez_r = 0.99999999 / f64::from(stepped);
                }
                x_ = self.point_cycle_r * square;
                if self.s_derez_r > 0.0 {
                    input_sample_r = self.point_ar + (self.point_br - self.point_ar) * x_;
                } else {
                    input_sample_r = 0.0;
                }
            }
            if bright_bez < 1.0 {
                self.bez_eq[BEZ_H_MCYCLE][1] += bright_bez;
                self.bez_eq[BEZ_HMAL][1] += input_sample_l * bright_bez;
                self.bez_eq[BEZ_HMAR][1] += input_sample_r * bright_bez;
                if self.bez_eq[BEZ_H_MCYCLE][1] > bright_trim {
                    self.bez_eq[BEZ_HMDL][1] = self.bez_eq[BEZ_HMCL][1];
                    self.bez_eq[BEZ_HMCL][1] = self.bez_eq[BEZ_HMBL][1];
                    self.bez_eq[BEZ_HMBL][1] =
                        self.bez_eq[BEZ_HMAL][1] * (0.5 - bright_bez * 0.082);
                    self.bez_eq[BEZ_HMAL][1] = 0.0;
                    self.bez_eq[BEZ_HMDR][1] = self.bez_eq[BEZ_HMCR][1];
                    self.bez_eq[BEZ_HMCR][1] = self.bez_eq[BEZ_HMBR][1];
                    self.bez_eq[BEZ_HMBR][1] =
                        self.bez_eq[BEZ_HMAR][1] * (0.5 - bright_bez * 0.082);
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
            if bassis_bez > 0.0 {
                self.bez_eq[BEZ_L_MCYCLE][1] += bassis_bez;
                self.bez_eq[BEZ_LMAL][1] += input_sample_l * bassis_bez;
                self.bez_eq[BEZ_LMAR][1] += input_sample_r * bassis_bez;
                if self.bez_eq[BEZ_L_MCYCLE][1] > bassis_trim {
                    self.bez_eq[BEZ_LMDL][1] = self.bez_eq[BEZ_LMCL][1];
                    self.bez_eq[BEZ_LMCL][1] = self.bez_eq[BEZ_LMBL][1];
                    self.bez_eq[BEZ_LMBL][1] =
                        self.bez_eq[BEZ_LMAL][1] * (0.5 - bassis_bez * 0.082);
                    self.bez_eq[BEZ_LMAL][1] = 0.0;
                    self.bez_eq[BEZ_LMDR][1] = self.bez_eq[BEZ_LMCR][1];
                    self.bez_eq[BEZ_LMCR][1] = self.bez_eq[BEZ_LMBR][1];
                    self.bez_eq[BEZ_LMBR][1] =
                        self.bez_eq[BEZ_LMAR][1] * (0.5 - bassis_bez * 0.082);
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
