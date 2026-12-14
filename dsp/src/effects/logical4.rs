//! Logical4 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Logical4",
    "rslogv",
    &[
        Parameter::new("Threshold", 0.5)
            .linear(-20.0, 20.0)
            .unit("dB"),
        Parameter::new("Ratio", 0.2)
            .curve(|x| x * x * 15.0 + 1.0)
            .unit("/1"),
        Parameter::new("Speed", 0.192_020_21)
            .curve(|x| x * x * 99.0 + 1.0)
            .unit("ms"),
        Parameter::new("MakeupGn", 0.5)
            .linear(-20.0, 20.0)
            .unit("dB"),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    control_apos_l: f64,
    control_aneg_l: f64,
    control_bpos_l: f64,
    control_bneg_l: f64,
    targetpos_l: f64,
    targetneg_l: f64,
    control_apos_bl: f64,
    control_aneg_bl: f64,
    control_bpos_bl: f64,
    control_bneg_bl: f64,
    targetpos_bl: f64,
    targetneg_bl: f64,
    control_apos_cl: f64,
    control_aneg_cl: f64,
    control_bpos_cl: f64,
    control_bneg_cl: f64,
    targetpos_cl: f64,
    targetneg_cl: f64,
    avg_al: f64,
    avg_bl: f64,
    avg_cl: f64,
    nvg_al: f64,
    nvg_bl: f64,
    nvg_cl: f64,
    d_l: Box<[f64]>,
    control_l: f64,
    b_l: Box<[f64]>,
    control_bl: f64,
    c_l: Box<[f64]>,
    control_cl: f64,
    control_apos_r: f64,
    control_aneg_r: f64,
    control_bpos_r: f64,
    control_bneg_r: f64,
    targetpos_r: f64,
    targetneg_r: f64,
    control_apos_br: f64,
    control_aneg_br: f64,
    control_bpos_br: f64,
    control_bneg_br: f64,
    targetpos_br: f64,
    targetneg_br: f64,
    control_apos_cr: f64,
    control_aneg_cr: f64,
    control_bpos_cr: f64,
    control_bneg_cr: f64,
    targetpos_cr: f64,
    targetneg_cr: f64,
    avg_ar: f64,
    avg_br: f64,
    avg_cr: f64,
    nvg_ar: f64,
    nvg_br: f64,
    nvg_cr: f64,
    d_r: Box<[f64]>,
    control_r: f64,
    b_r: Box<[f64]>,
    control_br: f64,
    c_r: Box<[f64]>,
    control_cr: f64,
    gcount: i32,
    fp_flip: bool,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        Self {
            control_apos_l: 1.0,
            control_aneg_l: 1.0,
            control_bpos_l: 1.0,
            control_bneg_l: 1.0,
            targetpos_l: 1.0,
            targetneg_l: 1.0,
            control_apos_bl: 1.0,
            control_aneg_bl: 1.0,
            control_bpos_bl: 1.0,
            control_bneg_bl: 1.0,
            targetpos_bl: 1.0,
            targetneg_bl: 1.0,
            control_apos_cl: 1.0,
            control_aneg_cl: 1.0,
            control_bpos_cl: 1.0,
            control_bneg_cl: 1.0,
            targetpos_cl: 1.0,
            targetneg_cl: 1.0,
            avg_al: 0.0,
            avg_bl: 0.0,
            avg_cl: 0.0,
            nvg_al: 0.0,
            nvg_bl: 0.0,
            nvg_cl: 0.0,
            d_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_l), 0.0, 1000),
            control_l: 0.0,
            b_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.b_l), 0.0, 1000),
            control_bl: 0.0,
            c_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.c_l), 0.0, 1000),
            control_cl: 0.0,
            control_apos_r: 1.0,
            control_aneg_r: 1.0,
            control_bpos_r: 1.0,
            control_bneg_r: 1.0,
            targetpos_r: 1.0,
            targetneg_r: 1.0,
            control_apos_br: 1.0,
            control_aneg_br: 1.0,
            control_bpos_br: 1.0,
            control_bneg_br: 1.0,
            targetpos_br: 1.0,
            targetneg_br: 1.0,
            control_apos_cr: 1.0,
            control_aneg_cr: 1.0,
            control_bpos_cr: 1.0,
            control_bneg_cr: 1.0,
            targetpos_cr: 1.0,
            targetneg_cr: 1.0,
            avg_ar: 0.0,
            avg_br: 0.0,
            avg_cr: 0.0,
            nvg_ar: 0.0,
            nvg_br: 0.0,
            nvg_cr: 0.0,
            d_r: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_r), 0.0, 1000),
            control_r: 0.0,
            b_r: crate::buffer(old.as_deref_mut().map(|s| &mut s.b_r), 0.0, 1000),
            control_br: 0.0,
            c_r: crate::buffer(old.map(|s| &mut s.c_r), 0.0, 1000),
            control_cr: 0.0,
            gcount: 0,
            fp_flip: true,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_threshold, control_ratio, control_speed, control_makeup_gn, control_dry_wet] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let fp_old: f64 = 0.6180339887498949;
        let fp_new: f64 = 1.0 - fp_old;
        let mut dry_sample_l: f32;
        let mut dry_sample_r: f32;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut inputpos: f64;
        let mut inputneg: f64;
        let mut calcpos: f64;
        let mut calcneg: f64;
        let mut outputpos: f64;
        let mut outputneg: f64;
        let mut totalmultiplier: f64;
        let inputgain = f64::powf(10.0, -(f64::from(control_threshold) * 40.0 - 20.0) / 20.0);
        let compoutgain: f64 = inputgain;
        let mut attackspeed: f64 = f64::from(control_speed * control_speed) * 99.0 + 1.0;
        attackspeed = 10.0 / f64::sqrt(attackspeed);
        let mut divisor: f64 = 0.000782 * attackspeed;
        divisor /= overallscale;
        let remainder: f64 = divisor;
        divisor = 1.0 - divisor;
        let mut divisor_b: f64 = 0.000819 * attackspeed;
        divisor_b /= overallscale;
        let remainder_b: f64 = divisor_b;
        divisor_b = 1.0 - divisor_b;
        let mut divisor_c: f64 = 0.000857;
        divisor_c /= overallscale;
        let remainder_c: f64 = divisor_c * attackspeed;
        divisor_c = 1.0 - divisor_c;
        let mut dynamic_divisor: f64;
        let mut dynamic_remainder: f64;
        let intensity: f64 = 0.0445556;
        let depth_a: f64 = 2.42;
        let mut offset_a: i32 = (depth_a * overallscale) as i32;
        offset_a = offset_a.clamp(1, 498);
        let depth_b: f64 = 2.42;
        let mut offset_b: i32 = (depth_b * overallscale) as i32;
        offset_b = offset_b.clamp(1, 498);
        let depth_c: f64 = 2.42;
        let mut offset_c: i32 = (depth_c * overallscale) as i32;
        offset_c = offset_c.clamp(1, 498);
        let mut clamp: f64;
        let mut thickness: f64;
        let mut out: f64;
        let mut bridgerectifier: f64;
        let power_sag: f64 = 0.0033002236853241027;
        let mut ratio = f64::sqrt(f64::from(control_ratio * control_ratio) * 15.0 + 1.0) - 1.0;
        ratio = ratio.clamp(0.0, 2.99999);
        let ratioselector: i32 = f64::floor(ratio) as i32;
        ratio -= f64::from(ratioselector);
        let inv_ratio: f64 = 1.0 - ratio;
        let mut out_sample_al: f64;
        let mut out_sample_bl: f64 = 0.0;
        let mut out_sample_cl: f64 = 0.0;
        let mut out_sample_ar: f64;
        let mut out_sample_br: f64 = 0.0;
        let mut out_sample_cr: f64 = 0.0;
        let outputgain = f64::powf(10.0, (f64::from(control_makeup_gn) * 40.0 - 20.0) / 20.0);
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            dry_sample_l = input_sample_l as f32;
            dry_sample_r = input_sample_r as f32;
            self.gcount -= 1;
            if self.gcount < 0 || self.gcount > 499 {
                self.gcount = 499;
            }
            self.d_l[(self.gcount + 499) as usize] = {
                self.d_l[self.gcount as usize] = f64::abs(input_sample_l)
                    * (intensity
                        - (self.control_apos_l
                            + self.control_bpos_l
                            + self.control_aneg_l
                            + self.control_bneg_l)
                            * power_sag);
                self.d_l[self.gcount as usize]
            };
            self.control_l += self.d_l[self.gcount as usize] / f64::from(offset_a);
            self.control_l -= self.d_l[(self.gcount + offset_a) as usize] / f64::from(offset_a);
            self.control_l -= 1e-06;
            clamp = 1.0;
            if self.control_l < 0.0 {
                self.control_l = 0.0;
            }
            if self.control_l > 1.0 {
                clamp -= self.control_l - 1.0;
                self.control_l = 1.0;
            }
            if clamp < 0.5 {
                clamp = 0.5;
            }
            thickness = (1.0 - self.control_l) * 2.0 - 1.0;
            out = f64::abs(thickness);
            bridgerectifier = f64::abs(input_sample_l);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            if thickness > 0.0 {
                bridgerectifier = f64::sin(bridgerectifier);
            } else {
                bridgerectifier = 1.0 - f64::cos(bridgerectifier);
            }
            if input_sample_l > 0.0 {
                input_sample_l = input_sample_l * (1.0 - out) + bridgerectifier * out;
            } else {
                input_sample_l = input_sample_l * (1.0 - out) - bridgerectifier * out;
            }
            if clamp != 1.0 {
                input_sample_l *= clamp;
            }
            self.d_r[(self.gcount + 499) as usize] = {
                self.d_r[self.gcount as usize] = f64::abs(input_sample_r)
                    * (intensity
                        - (self.control_apos_r
                            + self.control_bpos_r
                            + self.control_aneg_r
                            + self.control_bneg_r)
                            * power_sag);
                self.d_r[self.gcount as usize]
            };
            self.control_r += self.d_r[self.gcount as usize] / f64::from(offset_a);
            self.control_r -= self.d_r[(self.gcount + offset_a) as usize] / f64::from(offset_a);
            self.control_r -= 1e-06;
            clamp = 1.0;
            if self.control_r < 0.0 {
                self.control_r = 0.0;
            }
            if self.control_r > 1.0 {
                clamp -= self.control_r - 1.0;
                self.control_r = 1.0;
            }
            if clamp < 0.5 {
                clamp = 0.5;
            }
            thickness = (1.0 - self.control_r) * 2.0 - 1.0;
            out = f64::abs(thickness);
            bridgerectifier = f64::abs(input_sample_r);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            if thickness > 0.0 {
                bridgerectifier = f64::sin(bridgerectifier);
            } else {
                bridgerectifier = 1.0 - f64::cos(bridgerectifier);
            }
            if input_sample_r > 0.0 {
                input_sample_r = input_sample_r * (1.0 - out) + bridgerectifier * out;
            } else {
                input_sample_r = input_sample_r * (1.0 - out) - bridgerectifier * out;
            }
            if clamp != 1.0 {
                input_sample_r *= clamp;
            }
            if inputgain != 1.0 {
                input_sample_l *= inputgain;
            }
            inputpos = input_sample_l * fp_old + self.avg_al * fp_new + 1.0;
            self.avg_al = input_sample_l;
            if inputpos < 0.001 {
                inputpos = 0.001;
            }
            outputpos = inputpos / 2.0;
            if outputpos > 1.0 {
                outputpos = 1.0;
            }
            inputpos *= inputpos;
            dynamic_remainder = remainder * (inputpos + 1.0);
            if dynamic_remainder > 1.0 {
                dynamic_remainder = 1.0;
            }
            dynamic_divisor = 1.0 - dynamic_remainder;
            self.targetpos_l *= dynamic_divisor;
            self.targetpos_l += inputpos * dynamic_remainder;
            calcpos = f64::powf(1.0 / self.targetpos_l, 2.0);
            inputneg = -input_sample_l * fp_old + self.nvg_al * fp_new + 1.0;
            self.nvg_al = -input_sample_l;
            if inputneg < 0.001 {
                inputneg = 0.001;
            }
            outputneg = inputneg / 2.0;
            if outputneg > 1.0 {
                outputneg = 1.0;
            }
            inputneg *= inputneg;
            dynamic_remainder = remainder * (inputneg + 1.0);
            if dynamic_remainder > 1.0 {
                dynamic_remainder = 1.0;
            }
            dynamic_divisor = 1.0 - dynamic_remainder;
            self.targetneg_l *= dynamic_divisor;
            self.targetneg_l += inputneg * dynamic_remainder;
            calcneg = f64::powf(1.0 / self.targetneg_l, 2.0);
            if input_sample_l > 0.0 {
                if i32::from(true) == i32::from(self.fp_flip) {
                    self.control_apos_l *= divisor;
                    self.control_apos_l += calcpos * remainder;
                    if self.control_apos_r > self.control_apos_l {
                        self.control_apos_r = (self.control_apos_r + self.control_apos_l) * 0.5;
                    }
                } else {
                    self.control_bpos_l *= divisor;
                    self.control_bpos_l += calcpos * remainder;
                    if self.control_bpos_r > self.control_bpos_l {
                        self.control_bpos_r = (self.control_bpos_r + self.control_bpos_l) * 0.5;
                    }
                }
            } else if i32::from(true) == i32::from(self.fp_flip) {
                self.control_aneg_l *= divisor;
                self.control_aneg_l += calcneg * remainder;
                if self.control_aneg_r > self.control_aneg_l {
                    self.control_aneg_r = (self.control_aneg_r + self.control_aneg_l) * 0.5;
                }
            } else {
                self.control_bneg_l *= divisor;
                self.control_bneg_l += calcneg * remainder;
                if self.control_bneg_r > self.control_bneg_l {
                    self.control_bneg_r = (self.control_bneg_r + self.control_bneg_l) * 0.5;
                }
            }
            if i32::from(true) == i32::from(self.fp_flip) {
                totalmultiplier = self.control_apos_l * outputpos + self.control_aneg_l * outputneg;
            } else {
                totalmultiplier = self.control_bpos_l * outputpos + self.control_bneg_l * outputneg;
            }
            if totalmultiplier != 1.0 {
                input_sample_l *= totalmultiplier;
            }
            input_sample_l = input_sample_l.clamp(-36.0, 36.0);
            out_sample_al = input_sample_l / compoutgain;
            if inputgain != 1.0 {
                input_sample_r *= inputgain;
            }
            inputpos = input_sample_r * fp_old + self.avg_ar * fp_new + 1.0;
            self.avg_ar = input_sample_r;
            if inputpos < 0.001 {
                inputpos = 0.001;
            }
            outputpos = inputpos / 2.0;
            if outputpos > 1.0 {
                outputpos = 1.0;
            }
            inputpos *= inputpos;
            dynamic_remainder = remainder * (inputpos + 1.0);
            if dynamic_remainder > 1.0 {
                dynamic_remainder = 1.0;
            }
            dynamic_divisor = 1.0 - dynamic_remainder;
            self.targetpos_r *= dynamic_divisor;
            self.targetpos_r += inputpos * dynamic_remainder;
            calcpos = f64::powf(1.0 / self.targetpos_r, 2.0);
            inputneg = -input_sample_r * fp_old + self.nvg_ar * fp_new + 1.0;
            self.nvg_ar = -input_sample_r;
            if inputneg < 0.001 {
                inputneg = 0.001;
            }
            outputneg = inputneg / 2.0;
            if outputneg > 1.0 {
                outputneg = 1.0;
            }
            inputneg *= inputneg;
            dynamic_remainder = remainder * (inputneg + 1.0);
            if dynamic_remainder > 1.0 {
                dynamic_remainder = 1.0;
            }
            dynamic_divisor = 1.0 - dynamic_remainder;
            self.targetneg_r *= dynamic_divisor;
            self.targetneg_r += inputneg * dynamic_remainder;
            calcneg = f64::powf(1.0 / self.targetneg_r, 2.0);
            if input_sample_r > 0.0 {
                if i32::from(true) == i32::from(self.fp_flip) {
                    self.control_apos_r *= divisor;
                    self.control_apos_r += calcpos * remainder;
                    if self.control_apos_l > self.control_apos_r {
                        self.control_apos_l = (self.control_apos_r + self.control_apos_l) * 0.5;
                    }
                } else {
                    self.control_bpos_r *= divisor;
                    self.control_bpos_r += calcpos * remainder;
                    if self.control_bpos_l > self.control_bpos_r {
                        self.control_bpos_l = (self.control_bpos_r + self.control_bpos_l) * 0.5;
                    }
                }
            } else if i32::from(true) == i32::from(self.fp_flip) {
                self.control_aneg_r *= divisor;
                self.control_aneg_r += calcneg * remainder;
                if self.control_aneg_l > self.control_aneg_r {
                    self.control_aneg_l = (self.control_aneg_r + self.control_aneg_l) * 0.5;
                }
            } else {
                self.control_bneg_r *= divisor;
                self.control_bneg_r += calcneg * remainder;
                if self.control_bneg_l > self.control_bneg_r {
                    self.control_bneg_l = (self.control_bneg_r + self.control_bneg_l) * 0.5;
                }
            }
            if i32::from(true) == i32::from(self.fp_flip) {
                totalmultiplier = self.control_apos_r * outputpos + self.control_aneg_r * outputneg;
            } else {
                totalmultiplier = self.control_bpos_r * outputpos + self.control_bneg_r * outputneg;
            }
            if totalmultiplier != 1.0 {
                input_sample_r *= totalmultiplier;
            }
            input_sample_r = input_sample_r.clamp(-36.0, 36.0);
            out_sample_ar = input_sample_r / compoutgain;
            if ratioselector > 0 {
                self.b_l[(self.gcount + 499) as usize] = {
                    self.b_l[self.gcount as usize] = f64::abs(input_sample_l)
                        * (intensity
                            - (self.control_apos_bl
                                + self.control_bpos_bl
                                + self.control_aneg_bl
                                + self.control_bneg_bl)
                                * power_sag);
                    self.b_l[self.gcount as usize]
                };
                self.control_bl += self.b_l[self.gcount as usize] / f64::from(offset_b);
                self.control_bl -=
                    self.b_l[(self.gcount + offset_b) as usize] / f64::from(offset_b);
                self.control_bl -= 1e-06;
                clamp = 1.0;
                if self.control_bl < 0.0 {
                    self.control_bl = 0.0;
                }
                if self.control_bl > 1.0 {
                    clamp -= self.control_bl - 1.0;
                    self.control_bl = 1.0;
                }
                if clamp < 0.5 {
                    clamp = 0.5;
                }
                thickness = (1.0 - self.control_bl) * 2.0 - 1.0;
                out = f64::abs(thickness);
                bridgerectifier = f64::abs(input_sample_l);
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                if thickness > 0.0 {
                    bridgerectifier = f64::sin(bridgerectifier);
                } else {
                    bridgerectifier = 1.0 - f64::cos(bridgerectifier);
                }
                if input_sample_l > 0.0 {
                    input_sample_l = input_sample_l * (1.0 - out) + bridgerectifier * out;
                } else {
                    input_sample_l = input_sample_l * (1.0 - out) - bridgerectifier * out;
                }
                if clamp != 1.0 {
                    input_sample_l *= clamp;
                }
                self.b_r[(self.gcount + 499) as usize] = {
                    self.b_r[self.gcount as usize] = f64::abs(input_sample_r)
                        * (intensity
                            - (self.control_apos_br
                                + self.control_bpos_br
                                + self.control_aneg_br
                                + self.control_bneg_br)
                                * power_sag);
                    self.b_r[self.gcount as usize]
                };
                self.control_br += self.b_r[self.gcount as usize] / f64::from(offset_b);
                self.control_br -=
                    self.b_r[(self.gcount + offset_b) as usize] / f64::from(offset_b);
                self.control_br -= 1e-06;
                clamp = 1.0;
                if self.control_br < 0.0 {
                    self.control_br = 0.0;
                }
                if self.control_br > 1.0 {
                    clamp -= self.control_br - 1.0;
                    self.control_br = 1.0;
                }
                if clamp < 0.5 {
                    clamp = 0.5;
                }
                thickness = (1.0 - self.control_br) * 2.0 - 1.0;
                out = f64::abs(thickness);
                bridgerectifier = f64::abs(input_sample_r);
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                if thickness > 0.0 {
                    bridgerectifier = f64::sin(bridgerectifier);
                } else {
                    bridgerectifier = 1.0 - f64::cos(bridgerectifier);
                }
                if input_sample_r > 0.0 {
                    input_sample_r = input_sample_r * (1.0 - out) + bridgerectifier * out;
                } else {
                    input_sample_r = input_sample_r * (1.0 - out) - bridgerectifier * out;
                }
                if clamp != 1.0 {
                    input_sample_r *= clamp;
                }
                inputpos = input_sample_l * fp_old + self.avg_bl * fp_new + 1.0;
                self.avg_bl = input_sample_l;
                if inputpos < 0.001 {
                    inputpos = 0.001;
                }
                outputpos = inputpos / 2.0;
                if outputpos > 1.0 {
                    outputpos = 1.0;
                }
                inputpos *= inputpos;
                dynamic_remainder = remainder_b * (inputpos + 1.0);
                if dynamic_remainder > 1.0 {
                    dynamic_remainder = 1.0;
                }
                dynamic_divisor = 1.0 - dynamic_remainder;
                self.targetpos_bl *= dynamic_divisor;
                self.targetpos_bl += inputpos * dynamic_remainder;
                calcpos = f64::powf(1.0 / self.targetpos_bl, 2.0);
                inputneg = -input_sample_l * fp_old + self.nvg_bl * fp_new + 1.0;
                self.nvg_bl = -input_sample_l;
                if inputneg < 0.001 {
                    inputneg = 0.001;
                }
                outputneg = inputneg / 2.0;
                if outputneg > 1.0 {
                    outputneg = 1.0;
                }
                inputneg *= inputneg;
                dynamic_remainder = remainder_b * (inputneg + 1.0);
                if dynamic_remainder > 1.0 {
                    dynamic_remainder = 1.0;
                }
                dynamic_divisor = 1.0 - dynamic_remainder;
                self.targetneg_bl *= dynamic_divisor;
                self.targetneg_bl += inputneg * dynamic_remainder;
                calcneg = f64::powf(1.0 / self.targetneg_bl, 2.0);
                if input_sample_l > 0.0 {
                    if i32::from(true) == i32::from(self.fp_flip) {
                        self.control_apos_bl *= divisor_b;
                        self.control_apos_bl += calcpos * remainder_b;
                        if self.control_apos_br > self.control_apos_bl {
                            self.control_apos_br =
                                (self.control_apos_br + self.control_apos_bl) * 0.5;
                        }
                    } else {
                        self.control_bpos_bl *= divisor_b;
                        self.control_bpos_bl += calcpos * remainder_b;
                        if self.control_bpos_br > self.control_bpos_bl {
                            self.control_bpos_br =
                                (self.control_bpos_br + self.control_bpos_bl) * 0.5;
                        }
                    }
                } else if i32::from(true) == i32::from(self.fp_flip) {
                    self.control_aneg_bl *= divisor_b;
                    self.control_aneg_bl += calcneg * remainder_b;
                    if self.control_aneg_br > self.control_aneg_bl {
                        self.control_aneg_br = (self.control_aneg_br + self.control_aneg_bl) * 0.5;
                    }
                } else {
                    self.control_bneg_bl *= divisor_b;
                    self.control_bneg_bl += calcneg * remainder_b;
                    if self.control_bneg_br > self.control_bneg_bl {
                        self.control_bneg_br = (self.control_bneg_br + self.control_bneg_bl) * 0.5;
                    }
                }
                if i32::from(true) == i32::from(self.fp_flip) {
                    totalmultiplier =
                        self.control_apos_bl * outputpos + self.control_aneg_bl * outputneg;
                } else {
                    totalmultiplier =
                        self.control_bpos_bl * outputpos + self.control_bneg_bl * outputneg;
                }
                if totalmultiplier != 1.0 {
                    input_sample_l *= totalmultiplier;
                }
                input_sample_l = input_sample_l.clamp(-36.0, 36.0);
                out_sample_bl = input_sample_l / compoutgain;
                inputpos = input_sample_r * fp_old + self.avg_br * fp_new + 1.0;
                self.avg_br = input_sample_r;
                if inputpos < 0.001 {
                    inputpos = 0.001;
                }
                outputpos = inputpos / 2.0;
                if outputpos > 1.0 {
                    outputpos = 1.0;
                }
                inputpos *= inputpos;
                dynamic_remainder = remainder_b * (inputpos + 1.0);
                if dynamic_remainder > 1.0 {
                    dynamic_remainder = 1.0;
                }
                dynamic_divisor = 1.0 - dynamic_remainder;
                self.targetpos_br *= dynamic_divisor;
                self.targetpos_br += inputpos * dynamic_remainder;
                calcpos = f64::powf(1.0 / self.targetpos_br, 2.0);
                inputneg = -input_sample_r * fp_old + self.nvg_br * fp_new + 1.0;
                self.nvg_br = -input_sample_r;
                if inputneg < 0.001 {
                    inputneg = 0.001;
                }
                outputneg = inputneg / 2.0;
                if outputneg > 1.0 {
                    outputneg = 1.0;
                }
                inputneg *= inputneg;
                dynamic_remainder = remainder_b * (inputneg + 1.0);
                if dynamic_remainder > 1.0 {
                    dynamic_remainder = 1.0;
                }
                dynamic_divisor = 1.0 - dynamic_remainder;
                self.targetneg_br *= dynamic_divisor;
                self.targetneg_br += inputneg * dynamic_remainder;
                calcneg = f64::powf(1.0 / self.targetneg_br, 2.0);
                if input_sample_r > 0.0 {
                    if i32::from(true) == i32::from(self.fp_flip) {
                        self.control_apos_br *= divisor_b;
                        self.control_apos_br += calcpos * remainder_b;
                        if self.control_apos_bl > self.control_apos_br {
                            self.control_apos_bl =
                                (self.control_apos_br + self.control_apos_bl) * 0.5;
                        }
                    } else {
                        self.control_bpos_br *= divisor_b;
                        self.control_bpos_br += calcpos * remainder_b;
                        if self.control_bpos_bl > self.control_bpos_br {
                            self.control_bpos_bl =
                                (self.control_bpos_br + self.control_bpos_bl) * 0.5;
                        }
                    }
                } else if i32::from(true) == i32::from(self.fp_flip) {
                    self.control_aneg_br *= divisor_b;
                    self.control_aneg_br += calcneg * remainder_b;
                    if self.control_aneg_bl > self.control_aneg_br {
                        self.control_aneg_bl = (self.control_aneg_br + self.control_aneg_bl) * 0.5;
                    }
                } else {
                    self.control_bneg_br *= divisor_b;
                    self.control_bneg_br += calcneg * remainder_b;
                    if self.control_bneg_bl > self.control_bneg_br {
                        self.control_bneg_bl = (self.control_bneg_br + self.control_bneg_bl) * 0.5;
                    }
                }
                if i32::from(true) == i32::from(self.fp_flip) {
                    totalmultiplier =
                        self.control_apos_br * outputpos + self.control_aneg_br * outputneg;
                } else {
                    totalmultiplier =
                        self.control_bpos_br * outputpos + self.control_bneg_br * outputneg;
                }
                if totalmultiplier != 1.0 {
                    input_sample_r *= totalmultiplier;
                }
                input_sample_r = input_sample_r.clamp(-36.0, 36.0);
                out_sample_br = input_sample_r / compoutgain;
                if ratioselector > 1 {
                    self.c_l[(self.gcount + 499) as usize] = {
                        self.c_l[self.gcount as usize] = f64::abs(input_sample_l)
                            * (intensity
                                - (self.control_apos_cl
                                    + self.control_bpos_cl
                                    + self.control_aneg_cl
                                    + self.control_bneg_cl)
                                    * power_sag);
                        self.c_l[self.gcount as usize]
                    };
                    self.control_cl += self.c_l[self.gcount as usize] / f64::from(offset_c);
                    self.control_cl -=
                        self.c_l[(self.gcount + offset_b) as usize] / f64::from(offset_c);
                    self.control_cl -= 1e-06;
                    clamp = 1.0;
                    if self.control_cl < 0.0 {
                        self.control_cl = 0.0;
                    }
                    if self.control_cl > 1.0 {
                        clamp -= self.control_cl - 1.0;
                        self.control_cl = 1.0;
                    }
                    if clamp < 0.5 {
                        clamp = 0.5;
                    }
                    thickness = (1.0 - self.control_cl) * 2.0 - 1.0;
                    out = f64::abs(thickness);
                    bridgerectifier = f64::abs(input_sample_l);
                    if bridgerectifier > 1.57079633 {
                        bridgerectifier = 1.57079633;
                    }
                    if thickness > 0.0 {
                        bridgerectifier = f64::sin(bridgerectifier);
                    } else {
                        bridgerectifier = 1.0 - f64::cos(bridgerectifier);
                    }
                    if input_sample_l > 0.0 {
                        input_sample_l = input_sample_l * (1.0 - out) + bridgerectifier * out;
                    } else {
                        input_sample_l = input_sample_l * (1.0 - out) - bridgerectifier * out;
                    }
                    if clamp != 1.0 {
                        input_sample_l *= clamp;
                    }
                    self.c_r[(self.gcount + 499) as usize] = {
                        self.c_r[self.gcount as usize] = f64::abs(input_sample_r)
                            * (intensity
                                - (self.control_apos_cr
                                    + self.control_bpos_cr
                                    + self.control_aneg_cr
                                    + self.control_bneg_cr)
                                    * power_sag);
                        self.c_r[self.gcount as usize]
                    };
                    self.control_cr += self.c_r[self.gcount as usize] / f64::from(offset_c);
                    self.control_cr -=
                        self.c_r[(self.gcount + offset_b) as usize] / f64::from(offset_c);
                    self.control_cr -= 1e-06;
                    clamp = 1.0;
                    if self.control_cr < 0.0 {
                        self.control_cr = 0.0;
                    }
                    if self.control_cr > 1.0 {
                        clamp -= self.control_cr - 1.0;
                        self.control_cr = 1.0;
                    }
                    if clamp < 0.5 {
                        clamp = 0.5;
                    }
                    thickness = (1.0 - self.control_cr) * 2.0 - 1.0;
                    out = f64::abs(thickness);
                    bridgerectifier = f64::abs(input_sample_r);
                    if bridgerectifier > 1.57079633 {
                        bridgerectifier = 1.57079633;
                    }
                    if thickness > 0.0 {
                        bridgerectifier = f64::sin(bridgerectifier);
                    } else {
                        bridgerectifier = 1.0 - f64::cos(bridgerectifier);
                    }
                    if input_sample_r > 0.0 {
                        input_sample_r = input_sample_r * (1.0 - out) + bridgerectifier * out;
                    } else {
                        input_sample_r = input_sample_r * (1.0 - out) - bridgerectifier * out;
                    }
                    if clamp != 1.0 {
                        input_sample_r *= clamp;
                    }
                    inputpos = input_sample_l * fp_old + self.avg_cl * fp_new + 1.0;
                    self.avg_cl = input_sample_l;
                    if inputpos < 0.001 {
                        inputpos = 0.001;
                    }
                    outputpos = inputpos / 2.0;
                    if outputpos > 1.0 {
                        outputpos = 1.0;
                    }
                    inputpos *= inputpos;
                    dynamic_remainder = remainder_c * (inputpos + 1.0);
                    if dynamic_remainder > 1.0 {
                        dynamic_remainder = 1.0;
                    }
                    dynamic_divisor = 1.0 - dynamic_remainder;
                    self.targetpos_cl *= dynamic_divisor;
                    self.targetpos_cl += inputpos * dynamic_remainder;
                    calcpos = f64::powf(1.0 / self.targetpos_cl, 2.0);
                    inputneg = -input_sample_l * fp_old + self.nvg_cl * fp_new + 1.0;
                    self.nvg_cl = -input_sample_l;
                    if inputneg < 0.001 {
                        inputneg = 0.001;
                    }
                    outputneg = inputneg / 2.0;
                    if outputneg > 1.0 {
                        outputneg = 1.0;
                    }
                    inputneg *= inputneg;
                    dynamic_remainder = remainder_c * (inputneg + 1.0);
                    if dynamic_remainder > 1.0 {
                        dynamic_remainder = 1.0;
                    }
                    dynamic_divisor = 1.0 - dynamic_remainder;
                    self.targetneg_cl *= dynamic_divisor;
                    self.targetneg_cl += inputneg * dynamic_remainder;
                    calcneg = f64::powf(1.0 / self.targetneg_cl, 2.0);
                    if input_sample_l > 0.0 {
                        if i32::from(true) == i32::from(self.fp_flip) {
                            self.control_apos_cl *= divisor_c;
                            self.control_apos_cl += calcpos * remainder_c;
                            if self.control_apos_cr > self.control_apos_cl {
                                self.control_apos_cr =
                                    (self.control_apos_cr + self.control_apos_cl) * 0.5;
                            }
                        } else {
                            self.control_bpos_cl *= divisor_c;
                            self.control_bpos_cl += calcpos * remainder_c;
                            if self.control_bpos_cr > self.control_bpos_cl {
                                self.control_bpos_cr =
                                    (self.control_bpos_cr + self.control_bpos_cl) * 0.5;
                            }
                        }
                    } else if i32::from(true) == i32::from(self.fp_flip) {
                        self.control_aneg_cl *= divisor_c;
                        self.control_aneg_cl += calcneg * remainder_c;
                        if self.control_aneg_cr > self.control_aneg_cl {
                            self.control_aneg_cr =
                                (self.control_aneg_cr + self.control_aneg_cl) * 0.5;
                        }
                    } else {
                        self.control_bneg_cl *= divisor_c;
                        self.control_bneg_cl += calcneg * remainder_c;
                        if self.control_bneg_cr > self.control_bneg_cl {
                            self.control_bneg_cr =
                                (self.control_bneg_cr + self.control_bneg_cl) * 0.5;
                        }
                    }
                    if i32::from(true) == i32::from(self.fp_flip) {
                        totalmultiplier =
                            self.control_apos_cl * outputpos + self.control_aneg_cl * outputneg;
                    } else {
                        totalmultiplier =
                            self.control_bpos_cl * outputpos + self.control_bneg_cl * outputneg;
                    }
                    if totalmultiplier != 1.0 {
                        input_sample_l *= totalmultiplier;
                    }
                    input_sample_l = input_sample_l.clamp(-36.0, 36.0);
                    out_sample_cl = input_sample_l / compoutgain;
                    inputpos = input_sample_r * fp_old + self.avg_cr * fp_new + 1.0;
                    self.avg_cr = input_sample_r;
                    if inputpos < 0.001 {
                        inputpos = 0.001;
                    }
                    outputpos = inputpos / 2.0;
                    if outputpos > 1.0 {
                        outputpos = 1.0;
                    }
                    inputpos *= inputpos;
                    dynamic_remainder = remainder_c * (inputpos + 1.0);
                    if dynamic_remainder > 1.0 {
                        dynamic_remainder = 1.0;
                    }
                    dynamic_divisor = 1.0 - dynamic_remainder;
                    self.targetpos_cl *= dynamic_divisor;
                    self.targetpos_cl += inputpos * dynamic_remainder;
                    calcpos = f64::powf(1.0 / self.targetpos_cr, 2.0);
                    inputneg = -input_sample_r * fp_old + self.nvg_cr * fp_new + 1.0;
                    self.nvg_cr = -input_sample_r;
                    if inputneg < 0.001 {
                        inputneg = 0.001;
                    }
                    outputneg = inputneg / 2.0;
                    if outputneg > 1.0 {
                        outputneg = 1.0;
                    }
                    inputneg *= inputneg;
                    dynamic_remainder = remainder_c * (inputneg + 1.0);
                    if dynamic_remainder > 1.0 {
                        dynamic_remainder = 1.0;
                    }
                    dynamic_divisor = 1.0 - dynamic_remainder;
                    self.targetneg_cr *= dynamic_divisor;
                    self.targetneg_cr += inputneg * dynamic_remainder;
                    calcneg = f64::powf(1.0 / self.targetneg_cr, 2.0);
                    if input_sample_r > 0.0 {
                        if i32::from(true) == i32::from(self.fp_flip) {
                            self.control_apos_cr *= divisor_c;
                            self.control_apos_cr += calcpos * remainder_c;
                            if self.control_apos_cl > self.control_apos_cr {
                                self.control_apos_cl =
                                    (self.control_apos_cr + self.control_apos_cl) * 0.5;
                            }
                        } else {
                            self.control_bpos_cr *= divisor_c;
                            self.control_bpos_cr += calcpos * remainder_c;
                            if self.control_bpos_cl > self.control_bpos_cr {
                                self.control_bpos_cl =
                                    (self.control_bpos_cr + self.control_bpos_cl) * 0.5;
                            }
                        }
                    } else if i32::from(true) == i32::from(self.fp_flip) {
                        self.control_aneg_cr *= divisor_c;
                        self.control_aneg_cr += calcneg * remainder_c;
                        if self.control_aneg_cl > self.control_aneg_cr {
                            self.control_aneg_cl =
                                (self.control_aneg_cr + self.control_aneg_cl) * 0.5;
                        }
                    } else {
                        self.control_bneg_cr *= divisor_c;
                        self.control_bneg_cr += calcneg * remainder_c;
                        if self.control_bneg_cl > self.control_bneg_cr {
                            self.control_bneg_cl =
                                (self.control_bneg_cr + self.control_bneg_cl) * 0.5;
                        }
                    }
                    if i32::from(true) == i32::from(self.fp_flip) {
                        totalmultiplier =
                            self.control_apos_cr * outputpos + self.control_aneg_cr * outputneg;
                    } else {
                        totalmultiplier =
                            self.control_bpos_cr * outputpos + self.control_bneg_cr * outputneg;
                    }
                    if totalmultiplier != 1.0 {
                        input_sample_r *= totalmultiplier;
                    }
                    input_sample_r = input_sample_r.clamp(-36.0, 36.0);
                    out_sample_cr = input_sample_r / compoutgain;
                }
            }
            match ratioselector {
                0 => {
                    input_sample_l = f64::from(dry_sample_l) * inv_ratio + out_sample_al * ratio;
                    input_sample_r = f64::from(dry_sample_r) * inv_ratio + out_sample_ar * ratio;
                }
                1 => {
                    input_sample_l = out_sample_al * inv_ratio + out_sample_bl * ratio;
                    input_sample_r = out_sample_ar * inv_ratio + out_sample_br * ratio;
                }
                _ => {
                    input_sample_l = out_sample_bl * inv_ratio + out_sample_cl * ratio;
                    input_sample_r = out_sample_br * inv_ratio + out_sample_cr * ratio;
                }
            }
            if outputgain != 1.0 {
                input_sample_l *= outputgain;
                input_sample_r *= outputgain;
            }
            if wet != 1.0 {
                input_sample_l = input_sample_l * wet + f64::from(dry_sample_l) * (1.0 - wet);
                input_sample_r = input_sample_r * wet + f64::from(dry_sample_r) * (1.0 - wet);
            }
            self.fp_flip = !self.fp_flip;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
