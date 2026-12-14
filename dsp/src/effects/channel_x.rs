//! ChannelX · Airwindows (MIT)
use crate::{Descriptor, Kernel, Menu, Parameter};

const MODES: Menu = Menu::new(&["Neve", "API", "SSL", "Teac", "Mackie"]);

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ChannelX",
    "rschaX",
    &[
        Parameter::new("Console Type", 0.0).menu(MODES),
        Parameter::new("Drive", 0.0)
            .curve(|x| (x * 200.0).trunc())
            .unit("%"),
        Parameter::new("Output", 1.0),
    ],
);

const BIP_DV_LA: usize = 0;
const BIP_DV_LB: usize = 1;
const BIP_DV_LC: usize = 2;
const BIP_DV_LD: usize = 3;
const BIP_PV_LA: usize = 4;
const BIP_PV_LB: usize = 5;
const BIP_PV_LC: usize = 6;
const BIP_PV_LD: usize = 7;
const BIP_DV_RA: usize = 8;
const BIP_DV_RB: usize = 9;
const BIP_DV_RC: usize = 10;
const BIP_DV_RD: usize = 11;
const BIP_PV_RA: usize = 12;
const BIP_PV_RB: usize = 13;
const BIP_PV_RC: usize = 14;
const BIP_PV_RD: usize = 15;
const BIP_DRB_LA: usize = 16;
const BIP_DRB_LB: usize = 17;
const BIP_DRB_LC: usize = 18;
const BIP_DRB_LD: usize = 19;
const BIP_PRA_LA: usize = 20;
const BIP_PRA_LB: usize = 21;
const BIP_PRA_LC: usize = 22;
const BIP_PRA_LD: usize = 23;
const BIP_PRB_LA: usize = 24;
const BIP_PRB_LB: usize = 25;
const BIP_PRB_LC: usize = 26;
const BIP_PRB_LD: usize = 27;
const BIP_DRB_RA: usize = 28;
const BIP_DRB_RB: usize = 29;
const BIP_DRB_RC: usize = 30;
const BIP_DRB_RD: usize = 31;
const BIP_PRA_RA: usize = 32;
const BIP_PRA_RB: usize = 33;
const BIP_PRA_RC: usize = 34;
const BIP_PRA_RD: usize = 35;
const BIP_PRB_RA: usize = 36;
const BIP_PRB_RB: usize = 37;
const BIP_PRB_RC: usize = 38;
const BIP_PRB_RD: usize = 39;
#[derive(Debug)]
struct State {
    rb_sample_la: f64,
    rb_sample_ra: f64,
    rb_sample_lb: f64,
    rb_sample_rb: f64,
    last_sample_la: f64,
    last_sample_lb: f64,
    last_sample_lc: f64,
    last_sample_ra: f64,
    last_sample_rb: f64,
    last_sample_rc: f64,
    flip: bool,
    bip: [f64; 40],
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            rb_sample_la: 0.0,
            rb_sample_ra: 0.0,
            rb_sample_lb: 0.0,
            rb_sample_rb: 0.0,
            last_sample_la: 0.0,
            last_sample_lb: 0.0,
            last_sample_lc: 0.0,
            last_sample_ra: 0.0,
            last_sample_rb: 0.0,
            last_sample_rc: 0.0,
            flip: false,
            bip: [0.0; 40],
            noise: crate::noise::Stereo::default(),
        }
    }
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
        let &[control_console_type, control_drive, control_output] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut density = f64::from(control_drive) * 2.0;
        let mut phattity: f64 = density - 1.0;
        if density > 1.0 {
            density = 1.0;
        }
        if phattity < 0.0 {
            phattity = 0.0;
        }
        let non_lin: f64 = 5.0 - density;
        let output = f64::from(control_output);
        let mut rb_amount: f64 = 0.005832;
        let mut threshold: f64 = 0.33362176;
        match MODES.index(control_console_type) {
            0 => {
                rb_amount = 0.005832;
                threshold = 0.33362176;
            }
            1 => {
                rb_amount = 0.004096;
                threshold = 0.59969536;
            }
            2 => {
                rb_amount = 0.004913;
                threshold = 0.84934656;
            }
            3 => {
                rb_amount = 0.009216;
                threshold = 0.149;
            }
            4 => {
                rb_amount = 0.011449;
                threshold = 0.092;
            }
            _ => {}
        }
        rb_amount /= overallscale;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut dielectric_scale = f64::abs(2.0 - (input_sample_l + non_lin) / non_lin);
            if self.flip {
                self.rb_sample_la = self.rb_sample_la * (1.0 - rb_amount * dielectric_scale)
                    + input_sample_l * rb_amount * dielectric_scale;
                if f64::abs(self.rb_sample_la) > 1.18e-37 {
                    let bip_delta: f64 = input_sample_l;
                    input_sample_l *= self.rb_sample_la * 0.96;
                    input_sample_l = input_sample_l
                        * input_sample_l
                        * -0.166666666666666
                        * (input_sample_l * input_sample_l)
                        + input_sample_l;
                    input_sample_l /= self.rb_sample_la * 0.96;
                    self.bip[BIP_DRB_LA] = bip_delta - input_sample_l;
                    self.bip[BIP_DRB_LB] = self.bip[BIP_PRA_LA] - self.bip[BIP_DRB_LA];
                    self.bip[BIP_PRA_LA] = self.bip[BIP_DRB_LA];
                    self.bip[BIP_DRB_LC] = self.bip[BIP_PRA_LB] - self.bip[BIP_DRB_LB];
                    self.bip[BIP_PRA_LB] = self.bip[BIP_DRB_LB];
                    self.bip[BIP_DRB_LD] = self.bip[BIP_PRA_LC] - self.bip[BIP_DRB_LC];
                    self.bip[BIP_PRA_LC] = self.bip[BIP_DRB_LC];
                    let bip_drb_e: f64 = self.bip[BIP_PRA_LD] - self.bip[BIP_DRB_LD];
                    self.bip[BIP_PRA_LD] = self.bip[BIP_DRB_LD];
                    input_sample_l *= 1.0
                        + f64::abs(self.bip[BIP_DRB_LC]) * 0.0618
                        + f64::abs(self.bip[BIP_DRB_LD]) * -0.05982
                        + f64::abs(bip_drb_e) * 0.0206;
                }
                input_sample_l -= self.rb_sample_la * 0.92;
            } else {
                self.rb_sample_lb = self.rb_sample_lb * (1.0 - rb_amount * dielectric_scale)
                    + input_sample_l * rb_amount * dielectric_scale;
                if f64::abs(self.rb_sample_lb) > 1.18e-37 {
                    let bip_delta: f64 = input_sample_l;
                    input_sample_l *= self.rb_sample_lb * 0.96;
                    input_sample_l = input_sample_l
                        * input_sample_l
                        * -0.166666666666666
                        * (input_sample_l * input_sample_l)
                        + input_sample_l;
                    input_sample_l /= self.rb_sample_lb * 0.96;
                    self.bip[BIP_DRB_LA] = bip_delta - input_sample_l;
                    self.bip[BIP_DRB_LB] = self.bip[BIP_PRB_LA] - self.bip[BIP_DRB_LA];
                    self.bip[BIP_PRB_LA] = self.bip[BIP_DRB_LA];
                    self.bip[BIP_DRB_LC] = self.bip[BIP_PRB_LB] - self.bip[BIP_DRB_LB];
                    self.bip[BIP_PRB_LB] = self.bip[BIP_DRB_LB];
                    self.bip[BIP_DRB_LD] = self.bip[BIP_PRB_LC] - self.bip[BIP_DRB_LC];
                    self.bip[BIP_PRB_LC] = self.bip[BIP_DRB_LC];
                    let bip_drb_e: f64 = self.bip[BIP_PRB_LD] - self.bip[BIP_DRB_LD];
                    self.bip[BIP_PRB_LD] = self.bip[BIP_DRB_LD];
                    input_sample_l *= 1.0
                        + f64::abs(self.bip[BIP_DRB_LC]) * 0.0618
                        + f64::abs(self.bip[BIP_DRB_LD]) * -0.05982
                        + f64::abs(bip_drb_e) * 0.0206;
                }
                input_sample_l -= self.rb_sample_lb * 0.92;
            }
            dielectric_scale = f64::abs(2.0 - (input_sample_r + non_lin) / non_lin);
            if self.flip {
                self.rb_sample_ra = self.rb_sample_ra * (1.0 - rb_amount * dielectric_scale)
                    + input_sample_r * rb_amount * dielectric_scale;
                if f64::abs(self.rb_sample_ra) > 1.18e-37 {
                    let bip_delta: f64 = input_sample_r;
                    input_sample_r *= self.rb_sample_ra * 0.96;
                    input_sample_r = input_sample_r
                        * input_sample_r
                        * -0.166666666666666
                        * (input_sample_r * input_sample_r)
                        + input_sample_r;
                    input_sample_r /= self.rb_sample_ra * 0.96;
                    self.bip[BIP_DRB_RA] = bip_delta - input_sample_r;
                    self.bip[BIP_DRB_RB] = self.bip[BIP_PRA_RA] - self.bip[BIP_DRB_RA];
                    self.bip[BIP_PRA_RA] = self.bip[BIP_DRB_RA];
                    self.bip[BIP_DRB_RC] = self.bip[BIP_PRA_RB] - self.bip[BIP_DRB_RB];
                    self.bip[BIP_PRA_RB] = self.bip[BIP_DRB_RB];
                    self.bip[BIP_DRB_RD] = self.bip[BIP_PRA_RC] - self.bip[BIP_DRB_RC];
                    self.bip[BIP_PRA_RC] = self.bip[BIP_DRB_RC];
                    let bip_drb_e: f64 = self.bip[BIP_PRA_RD] - self.bip[BIP_DRB_RD];
                    self.bip[BIP_PRA_RD] = self.bip[BIP_DRB_RD];
                    input_sample_r *= 1.0
                        + f64::abs(self.bip[BIP_DRB_RC]) * 0.0618
                        + f64::abs(self.bip[BIP_DRB_RD]) * -0.05982
                        + f64::abs(bip_drb_e) * 0.0206;
                }
                input_sample_r -= self.rb_sample_ra * 0.92;
            } else {
                self.rb_sample_rb = self.rb_sample_rb * (1.0 - rb_amount * dielectric_scale)
                    + input_sample_r * rb_amount * dielectric_scale;
                if f64::abs(self.rb_sample_rb) > 1.18e-37 {
                    let bip_delta: f64 = input_sample_r;
                    input_sample_r *= self.rb_sample_rb * 0.96;
                    input_sample_r = input_sample_r
                        * input_sample_r
                        * -0.166666666666666
                        * (input_sample_r * input_sample_r)
                        + input_sample_r;
                    input_sample_r /= self.rb_sample_rb * 0.96;
                    self.bip[BIP_DRB_RA] = bip_delta - input_sample_r;
                    self.bip[BIP_DRB_RB] = self.bip[BIP_PRB_RA] - self.bip[BIP_DRB_RA];
                    self.bip[BIP_PRB_RA] = self.bip[BIP_DRB_RA];
                    self.bip[BIP_DRB_RC] = self.bip[BIP_PRB_RB] - self.bip[BIP_DRB_RB];
                    self.bip[BIP_PRB_RB] = self.bip[BIP_DRB_RB];
                    self.bip[BIP_DRB_RD] = self.bip[BIP_PRB_RC] - self.bip[BIP_DRB_RC];
                    self.bip[BIP_PRB_RC] = self.bip[BIP_DRB_RC];
                    let bip_drb_e: f64 = self.bip[BIP_PRB_RD] - self.bip[BIP_DRB_RD];
                    self.bip[BIP_PRB_RD] = self.bip[BIP_DRB_RD];
                    input_sample_r *= 1.0
                        + f64::abs(self.bip[BIP_DRB_RC]) * 0.0618
                        + f64::abs(self.bip[BIP_DRB_RD]) * -0.05982
                        + f64::abs(bip_drb_e) * 0.0206;
                }
                input_sample_r -= self.rb_sample_rb * 0.92;
            }
            let mut bip_delta: f64 = input_sample_l;
            let mut dry_sample: f64 = input_sample_l;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            let mut phat_sample: f64 = input_sample_l * 1.57079633;
            let mut x_: f64 = phat_sample;
            x_ *= x_;
            let mut temp: f64 = phat_sample * x_;
            phat_sample -= temp * 0.16666666666666666;
            temp *= x_;
            phat_sample += temp * 0.008333333333333333;
            temp *= x_;
            phat_sample -= temp * 0.0001984126984126984;
            temp *= x_;
            phat_sample += temp * 2.7557319223985893e-06;
            temp *= x_;
            phat_sample -= temp * 2.505210838544172e-08;
            temp *= x_;
            phat_sample += temp * 1.6059043836821613e-10;
            temp *= x_;
            phat_sample -= temp * 7.647163731819816e-13;
            temp *= x_;
            phat_sample += temp * 2.8114572543455206e-15;
            temp *= x_;
            phat_sample -= temp * 8.22063524662433e-18;
            temp *= x_;
            phat_sample += temp * 1.957294106339126e-20;
            input_sample_l *= 1.2533141373155;
            let mut dist_sample: f64 = input_sample_l * f64::abs(input_sample_l);
            x_ = dist_sample;
            x_ *= x_;
            temp = dist_sample * x_;
            dist_sample -= temp * 0.16666666666666666;
            temp *= x_;
            dist_sample += temp * 0.008333333333333333;
            temp *= x_;
            dist_sample -= temp * 0.0001984126984126984;
            temp *= x_;
            dist_sample += temp * 2.7557319223985893e-06;
            temp *= x_;
            dist_sample -= temp * 2.505210838544172e-08;
            temp *= x_;
            dist_sample += temp * 1.6059043836821613e-10;
            temp *= x_;
            dist_sample -= temp * 7.647163731819816e-13;
            temp *= x_;
            dist_sample += temp * 2.8114572543455206e-15;
            temp *= x_;
            dist_sample -= temp * 8.22063524662433e-18;
            temp *= x_;
            dist_sample += temp * 1.957294106339126e-20;
            dist_sample /= if f64::abs(input_sample_l) == 0.0 {
                1.0
            } else {
                f64::abs(input_sample_l)
            };
            input_sample_l = dist_sample;
            if density < 1.0 {
                input_sample_l = dry_sample * (1.0 - density) + dist_sample * density;
            }
            if phattity > 0.0 {
                input_sample_l = input_sample_l * (1.0 - phattity) + phat_sample * phattity;
            }
            self.bip[BIP_DV_LA] = bip_delta - input_sample_l;
            self.bip[BIP_DV_LB] = self.bip[BIP_PV_LA] - self.bip[BIP_DV_LA];
            self.bip[BIP_PV_LA] = self.bip[BIP_DV_LA];
            self.bip[BIP_DV_LC] = self.bip[BIP_PV_LB] - self.bip[BIP_DV_LB];
            self.bip[BIP_PV_LB] = self.bip[BIP_DV_LB];
            self.bip[BIP_DV_LD] = self.bip[BIP_PV_LC] - self.bip[BIP_DV_LC];
            self.bip[BIP_PV_LC] = self.bip[BIP_DV_LC];
            let mut bip_dv_e: f64 = self.bip[BIP_PV_LD] - self.bip[BIP_DV_LD];
            self.bip[BIP_PV_LD] = self.bip[BIP_DV_LD];
            input_sample_l *= 1.0
                + f64::abs(self.bip[BIP_DV_LC]) * 0.0618
                + f64::abs(self.bip[BIP_DV_LD]) * -0.05982
                + f64::abs(bip_dv_e) * 0.0206;
            bip_delta = input_sample_r;
            dry_sample = input_sample_r;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            phat_sample = input_sample_r * 1.57079633;
            x_ = phat_sample;
            x_ *= x_;
            temp = phat_sample * x_;
            phat_sample -= temp * 0.16666666666666666;
            temp *= x_;
            phat_sample += temp * 0.008333333333333333;
            temp *= x_;
            phat_sample -= temp * 0.0001984126984126984;
            temp *= x_;
            phat_sample += temp * 2.7557319223985893e-06;
            temp *= x_;
            phat_sample -= temp * 2.505210838544172e-08;
            temp *= x_;
            phat_sample += temp * 1.6059043836821613e-10;
            temp *= x_;
            phat_sample -= temp * 7.647163731819816e-13;
            temp *= x_;
            phat_sample += temp * 2.8114572543455206e-15;
            temp *= x_;
            phat_sample -= temp * 8.22063524662433e-18;
            temp *= x_;
            phat_sample += temp * 1.957294106339126e-20;
            input_sample_r *= 1.2533141373155;
            dist_sample = input_sample_r * f64::abs(input_sample_r);
            x_ = dist_sample;
            x_ *= x_;
            temp = dist_sample * x_;
            dist_sample -= temp * 0.16666666666666666;
            temp *= x_;
            dist_sample += temp * 0.008333333333333333;
            temp *= x_;
            dist_sample -= temp * 0.0001984126984126984;
            temp *= x_;
            dist_sample += temp * 2.7557319223985893e-06;
            temp *= x_;
            dist_sample -= temp * 2.505210838544172e-08;
            temp *= x_;
            dist_sample += temp * 1.6059043836821613e-10;
            temp *= x_;
            dist_sample -= temp * 7.647163731819816e-13;
            temp *= x_;
            dist_sample += temp * 2.8114572543455206e-15;
            temp *= x_;
            dist_sample -= temp * 8.22063524662433e-18;
            temp *= x_;
            dist_sample += temp * 1.957294106339126e-20;
            dist_sample /= if f64::abs(input_sample_r) == 0.0 {
                1.0
            } else {
                f64::abs(input_sample_r)
            };
            input_sample_r = dist_sample;
            if density < 1.0 {
                input_sample_r = dry_sample * (1.0 - density) + dist_sample * density;
            }
            if phattity > 0.0 {
                input_sample_r = input_sample_r * (1.0 - phattity) + phat_sample * phattity;
            }
            self.bip[BIP_DV_RA] = bip_delta - input_sample_r;
            self.bip[BIP_DV_RB] = self.bip[BIP_PV_RA] - self.bip[BIP_DV_RA];
            self.bip[BIP_PV_RA] = self.bip[BIP_DV_RA];
            self.bip[BIP_DV_RC] = self.bip[BIP_PV_RB] - self.bip[BIP_DV_RB];
            self.bip[BIP_PV_RB] = self.bip[BIP_DV_RB];
            self.bip[BIP_DV_RD] = self.bip[BIP_PV_RC] - self.bip[BIP_DV_RC];
            self.bip[BIP_PV_RC] = self.bip[BIP_DV_RC];
            bip_dv_e = self.bip[BIP_PV_RD] - self.bip[BIP_DV_RD];
            self.bip[BIP_PV_RD] = self.bip[BIP_DV_RD];
            input_sample_r *= 1.0
                + f64::abs(self.bip[BIP_DV_RC]) * 0.0618
                + f64::abs(self.bip[BIP_DV_RD]) * -0.05982
                + f64::abs(bip_dv_e) * 0.0206;
            let mut clamp: f64 = (self.last_sample_lb - self.last_sample_lc) * 0.381966011250105;
            clamp -= (self.last_sample_la - self.last_sample_lb) * 0.6180339887498949;
            clamp += input_sample_l - self.last_sample_la;
            self.last_sample_lc = self.last_sample_lb;
            self.last_sample_lb = self.last_sample_la;
            self.last_sample_la = input_sample_l;
            if clamp > threshold {
                input_sample_l = self.last_sample_lb + threshold;
            }
            if -clamp > threshold {
                input_sample_l = self.last_sample_lb - threshold;
            }
            self.last_sample_la =
                self.last_sample_la * 0.381966011250105 + input_sample_l * 0.6180339887498949;
            clamp = (self.last_sample_rb - self.last_sample_rc) * 0.381966011250105;
            clamp -= (self.last_sample_ra - self.last_sample_rb) * 0.6180339887498949;
            clamp += input_sample_r - self.last_sample_ra;
            self.last_sample_rc = self.last_sample_rb;
            self.last_sample_rb = self.last_sample_ra;
            self.last_sample_ra = input_sample_r;
            if clamp > threshold {
                input_sample_r = self.last_sample_rb + threshold;
            }
            if -clamp > threshold {
                input_sample_r = self.last_sample_rb - threshold;
            }
            self.last_sample_ra =
                self.last_sample_ra * 0.381966011250105 + input_sample_r * 0.6180339887498949;
            self.flip = !self.flip;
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
