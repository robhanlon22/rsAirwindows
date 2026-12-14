//! PunchyDeluxe · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PunchyDeluxe",
    "rspudx",
    &[
        Parameter::new("Hell", 0.5),
        Parameter::new("Fizz", 0.5),
        Parameter::new("Pick", 0.5),
        Parameter::new("Satan", 0.5),
        Parameter::new("Danger", 0.5),
        Parameter::new("Crtical", 0.5),
        Parameter::new("H Meat", 0.5),
        Parameter::new("L Meat", 0.5),
        Parameter::new("Swing", 0.5),
        Parameter::new("Rarely", 0.5),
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
#[derive(Debug)]
struct State {
    bip: Box<[[f64; 16]]>,
    bop: [f64; 16],
    ang_sl: Box<[[f64; 16]]>,
    ang_al: Box<[[f64; 16]]>,
    ang_sr: Box<[[f64; 16]]>,
    ang_ar: Box<[[f64; 16]]>,
    ang_g: [f64; 16],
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
            bip: crate::buffer(old.as_deref_mut().map(|s| &mut s.bip), [0.0; 16], 16),
            bop: [0.0; 16],
            ang_sl: crate::buffer(old.as_deref_mut().map(|s| &mut s.ang_sl), [0.0; 16], 18),
            ang_al: crate::buffer(old.as_deref_mut().map(|s| &mut s.ang_al), [0.0; 16], 18),
            ang_sr: crate::buffer(old.as_deref_mut().map(|s| &mut s.ang_sr), [0.0; 16], 18),
            ang_ar: crate::buffer(old.map(|s| &mut s.ang_ar), [0.0; 16], 18),
            ang_g: [0.0; 16],
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<10> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_hell, control_fizz, control_pick, control_satan, control_danger, control_crtical, control_h_meat, control_l_meat, control_swing, control_rarely] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let mut drive: f64 = 1.0;
        let mut pad: f64 = 1.0;
        self.ang_g[1] = f64::sqrt(f64::from(control_hell) * 2.0);
        if pad > self.ang_g[1] {
            pad = self.ang_g[1];
        }
        if drive < self.ang_g[1] {
            drive = self.ang_g[1];
        }
        self.ang_g[0] = (1.0 + self.ang_g[1]) * 0.5;
        if self.ang_g[0] > self.ang_g[1] {
            self.ang_g[0] = self.ang_g[1];
        }
        self.ang_g[2] = f64::sqrt(f64::from(control_fizz) * 2.0);
        if pad > self.ang_g[2] {
            pad = self.ang_g[2];
        }
        if drive < self.ang_g[2] {
            drive = self.ang_g[2];
        }
        self.ang_g[3] = f64::sqrt(f64::from(control_pick) * 2.0);
        if pad > self.ang_g[3] {
            pad = self.ang_g[3];
        }
        if drive < self.ang_g[3] {
            drive = self.ang_g[3];
        }
        self.ang_g[4] = f64::sqrt(f64::from(control_satan) * 2.0);
        if pad > self.ang_g[4] {
            pad = self.ang_g[4];
        }
        if drive < self.ang_g[4] {
            drive = self.ang_g[4];
        }
        self.ang_g[5] = f64::sqrt(f64::from(control_danger) * 2.0);
        if pad > self.ang_g[5] {
            pad = self.ang_g[5];
        }
        if drive < self.ang_g[5] {
            drive = self.ang_g[5];
        }
        self.ang_g[6] = f64::sqrt(f64::from(control_crtical) * 2.0);
        if pad > self.ang_g[6] {
            pad = self.ang_g[6];
        }
        if drive < self.ang_g[6] {
            drive = self.ang_g[6];
        }
        self.ang_g[7] = f64::sqrt(f64::from(control_h_meat) * 2.0);
        if pad > self.ang_g[7] {
            pad = self.ang_g[7];
        }
        if drive < self.ang_g[7] {
            drive = self.ang_g[7];
        }
        self.ang_g[8] = f64::sqrt(f64::from(control_l_meat) * 2.0);
        if pad > self.ang_g[8] {
            pad = self.ang_g[8];
        }
        if drive < self.ang_g[8] {
            drive = self.ang_g[8];
        }
        self.ang_g[9] = f64::sqrt(f64::from(control_swing) * 2.0);
        if pad > self.ang_g[9] {
            pad = self.ang_g[9];
        }
        if drive < self.ang_g[9] {
            drive = self.ang_g[9];
        }
        self.ang_g[10] = f64::sqrt(f64::from(control_rarely) * 2.0);
        if pad > self.ang_g[10] {
            pad = self.ang_g[10];
        }
        if drive < self.ang_g[10] {
            drive = self.ang_g[10];
        }
        self.ang_g[11] = 1.0;
        self.ang_g[12] = 1.0;
        pad = f64::sqrt(pad);
        let poles: i32 = (drive * 11.0) as i32;
        let tune: f64 = 0.618 + overallscale * 0.0055;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            {
                let mut x: i32 = 0;
                while x < poles {
                    let mut fr: f64 = 0.92 / overallscale + overallscale * 0.01;
                    let mut band: f64 = input_sample_l;
                    input_sample_l = 0.0;
                    for y in 0i32..12 {
                        self.ang_al[x as usize][y as usize] = self.ang_al[x as usize][y as usize]
                            * (1.0 - fr)
                            + (band - self.ang_sl[x as usize][y as usize]) * fr;
                        let temp: f64 = band;
                        band = (self.ang_sl[x as usize][y as usize]
                            + self.ang_al[x as usize][y as usize] * fr)
                            * (1.0 - fr)
                            + band * fr;
                        self.ang_sl[x as usize][y as usize] = (self.ang_sl[x as usize][y as usize]
                            + self.ang_al[x as usize][y as usize] * fr)
                            * (1.0 - fr)
                            + band * fr;
                        input_sample_l += (temp - band) * self.ang_g[y as usize];
                        fr *= tune;
                    }
                    input_sample_l += band;
                    input_sample_l *= drive;
                    let mut bip_delta: f64 = input_sample_l;
                    input_sample_l = input_sample_l
                        .clamp(-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2);
                    let mut x_: f64 = input_sample_l;
                    x_ *= x_;
                    let mut temp: f64 = input_sample_l * x_;
                    input_sample_l -= temp * 0.16666666666666666;
                    temp *= x_;
                    input_sample_l += temp * 0.008333333333333333;
                    temp *= x_;
                    input_sample_l -= temp * 0.0001984126984126984;
                    temp *= x_;
                    input_sample_l += temp * 2.7557319223985893e-06;
                    temp *= x_;
                    input_sample_l -= temp * 2.505210838544172e-08;
                    temp *= x_;
                    input_sample_l += temp * 1.6059043836821613e-10;
                    temp *= x_;
                    input_sample_l -= temp * 7.647163731819816e-13;
                    temp *= x_;
                    input_sample_l += temp * 2.8114572543455206e-15;
                    temp *= x_;
                    input_sample_l -= temp * 8.22063524662433e-18;
                    temp *= x_;
                    input_sample_l += temp * 1.957294106339126e-20;
                    self.bip[BIP_DV_LA][x as usize] = bip_delta - input_sample_l;
                    self.bip[BIP_DV_LB][x as usize] =
                        self.bip[BIP_PV_LA][x as usize] - self.bip[BIP_DV_LA][x as usize];
                    self.bip[BIP_PV_LA][x as usize] = self.bip[BIP_DV_LA][x as usize];
                    self.bip[BIP_DV_LC][x as usize] =
                        self.bip[BIP_PV_LB][x as usize] - self.bip[BIP_DV_LB][x as usize];
                    self.bip[BIP_PV_LB][x as usize] = self.bip[BIP_DV_LB][x as usize];
                    self.bip[BIP_DV_LD][x as usize] =
                        self.bip[BIP_PV_LC][x as usize] - self.bip[BIP_DV_LC][x as usize];
                    self.bip[BIP_PV_LC][x as usize] = self.bip[BIP_DV_LC][x as usize];
                    let mut bip_dv_e: f64 =
                        self.bip[BIP_PV_LD][x as usize] - self.bip[BIP_DV_LD][x as usize];
                    self.bip[BIP_PV_LD][x as usize] = self.bip[BIP_DV_LD][x as usize];
                    input_sample_l *= 1.0
                        + f64::abs(self.bip[BIP_DV_LC][x as usize]) * 0.0618
                        + f64::abs(self.bip[BIP_DV_LD][x as usize]) * -0.05982
                        + f64::abs(bip_dv_e) * 0.0206;
                    fr = 0.92 / overallscale + overallscale * 0.01;
                    band = input_sample_r;
                    input_sample_r = 0.0;
                    for y in 0i32..12 {
                        self.ang_ar[x as usize][y as usize] = self.ang_ar[x as usize][y as usize]
                            * (1.0 - fr)
                            + (band - self.ang_sr[x as usize][y as usize]) * fr;
                        let temp: f64 = band;
                        band = (self.ang_sr[x as usize][y as usize]
                            + self.ang_ar[x as usize][y as usize] * fr)
                            * (1.0 - fr)
                            + band * fr;
                        self.ang_sr[x as usize][y as usize] = (self.ang_sr[x as usize][y as usize]
                            + self.ang_ar[x as usize][y as usize] * fr)
                            * (1.0 - fr)
                            + band * fr;
                        input_sample_r += (temp - band) * self.ang_g[y as usize];
                        fr *= tune;
                    }
                    input_sample_r += band;
                    input_sample_r *= drive;
                    bip_delta = input_sample_r;
                    input_sample_r = input_sample_r
                        .clamp(-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2);
                    x_ = input_sample_r;
                    x_ *= x_;
                    temp = input_sample_r * x_;
                    input_sample_r -= temp * 0.16666666666666666;
                    temp *= x_;
                    input_sample_r += temp * 0.008333333333333333;
                    temp *= x_;
                    input_sample_r -= temp * 0.0001984126984126984;
                    temp *= x_;
                    input_sample_r += temp * 2.7557319223985893e-06;
                    temp *= x_;
                    input_sample_r -= temp * 2.505210838544172e-08;
                    temp *= x_;
                    input_sample_r += temp * 1.6059043836821613e-10;
                    temp *= x_;
                    input_sample_r -= temp * 7.647163731819816e-13;
                    temp *= x_;
                    input_sample_r += temp * 2.8114572543455206e-15;
                    temp *= x_;
                    input_sample_r -= temp * 8.22063524662433e-18;
                    temp *= x_;
                    input_sample_r += temp * 1.957294106339126e-20;
                    self.bip[BIP_DV_RA][x as usize] = bip_delta - input_sample_r;
                    self.bip[BIP_DV_RB][x as usize] =
                        self.bip[BIP_PV_RA][x as usize] - self.bip[BIP_DV_RA][x as usize];
                    self.bip[BIP_PV_RA][x as usize] = self.bip[BIP_DV_RA][x as usize];
                    self.bip[BIP_DV_RC][x as usize] =
                        self.bip[BIP_PV_RB][x as usize] - self.bip[BIP_DV_RB][x as usize];
                    self.bip[BIP_PV_RB][x as usize] = self.bip[BIP_DV_RB][x as usize];
                    self.bip[BIP_DV_RD][x as usize] =
                        self.bip[BIP_PV_RC][x as usize] - self.bip[BIP_DV_RC][x as usize];
                    self.bip[BIP_PV_RC][x as usize] = self.bip[BIP_DV_RC][x as usize];
                    bip_dv_e = self.bip[BIP_PV_RD][x as usize] - self.bip[BIP_DV_RD][x as usize];
                    self.bip[BIP_PV_RD][x as usize] = self.bip[BIP_DV_RD][x as usize];
                    input_sample_r *= 1.0
                        + f64::abs(self.bip[BIP_DV_RC][x as usize]) * 0.0618
                        + f64::abs(self.bip[BIP_DV_RD][x as usize]) * -0.05982
                        + f64::abs(bip_dv_e) * 0.0206;
                    x += 1;
                }
            }
            if pad < 1.0 {
                input_sample_l *= pad;
                input_sample_r *= pad;
            }
            let mut bop_delta: f64 = input_sample_l;
            input_sample_l =
                input_sample_l.clamp(-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2);
            let mut x_: f64 = input_sample_l;
            x_ *= x_;
            let mut temp: f64 = input_sample_l * x_;
            input_sample_l -= temp * 0.16666666666666666;
            temp *= x_;
            input_sample_l += temp * 0.008333333333333333;
            temp *= x_;
            input_sample_l -= temp * 0.0001984126984126984;
            temp *= x_;
            input_sample_l += temp * 2.7557319223985893e-06;
            temp *= x_;
            input_sample_l -= temp * 2.505210838544172e-08;
            temp *= x_;
            input_sample_l += temp * 1.6059043836821613e-10;
            temp *= x_;
            input_sample_l -= temp * 7.647163731819816e-13;
            temp *= x_;
            input_sample_l += temp * 2.8114572543455206e-15;
            temp *= x_;
            input_sample_l -= temp * 8.22063524662433e-18;
            temp *= x_;
            input_sample_l += temp * 1.957294106339126e-20;
            self.bop[BIP_DV_LA] = bop_delta - input_sample_l;
            self.bop[BIP_DV_LB] = self.bop[BIP_PV_LA] - self.bop[BIP_DV_LA];
            self.bop[BIP_PV_LA] = self.bop[BIP_DV_LA];
            self.bop[BIP_DV_LC] = self.bop[BIP_PV_LB] - self.bop[BIP_DV_LB];
            self.bop[BIP_PV_LB] = self.bop[BIP_DV_LB];
            self.bop[BIP_DV_LD] = self.bop[BIP_PV_LC] - self.bop[BIP_DV_LC];
            self.bop[BIP_PV_LC] = self.bop[BIP_DV_LC];
            let mut bop_dv_e: f64 = self.bop[BIP_PV_LD] - self.bop[BIP_DV_LD];
            self.bop[BIP_PV_LD] = self.bop[BIP_DV_LD];
            input_sample_l *= 1.0
                + f64::abs(self.bop[BIP_DV_LC]) * 0.0618
                + f64::abs(self.bop[BIP_DV_LD]) * -0.05982
                + f64::abs(bop_dv_e) * 0.0206;
            bop_delta = input_sample_r;
            input_sample_r =
                input_sample_r.clamp(-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2);
            x_ = input_sample_r;
            x_ *= x_;
            temp = input_sample_r * x_;
            input_sample_r -= temp * 0.16666666666666666;
            temp *= x_;
            input_sample_r += temp * 0.008333333333333333;
            temp *= x_;
            input_sample_r -= temp * 0.0001984126984126984;
            temp *= x_;
            input_sample_r += temp * 2.7557319223985893e-06;
            temp *= x_;
            input_sample_r -= temp * 2.505210838544172e-08;
            temp *= x_;
            input_sample_r += temp * 1.6059043836821613e-10;
            temp *= x_;
            input_sample_r -= temp * 7.647163731819816e-13;
            temp *= x_;
            input_sample_r += temp * 2.8114572543455206e-15;
            temp *= x_;
            input_sample_r -= temp * 8.22063524662433e-18;
            temp *= x_;
            input_sample_r += temp * 1.957294106339126e-20;
            self.bop[BIP_DV_RA] = bop_delta - input_sample_r;
            self.bop[BIP_DV_RB] = self.bop[BIP_PV_RA] - self.bop[BIP_DV_RA];
            self.bop[BIP_PV_RA] = self.bop[BIP_DV_RA];
            self.bop[BIP_DV_RC] = self.bop[BIP_PV_RB] - self.bop[BIP_DV_RB];
            self.bop[BIP_PV_RB] = self.bop[BIP_DV_RB];
            self.bop[BIP_DV_RD] = self.bop[BIP_PV_RC] - self.bop[BIP_DV_RC];
            self.bop[BIP_PV_RC] = self.bop[BIP_DV_RC];
            bop_dv_e = self.bop[BIP_PV_RD] - self.bop[BIP_DV_RD];
            self.bop[BIP_PV_RD] = self.bop[BIP_DV_RD];
            input_sample_r *= 1.0
                + f64::abs(self.bop[BIP_DV_RC]) * 0.0618
                + f64::abs(self.bop[BIP_DV_RD]) * -0.05982
                + f64::abs(bop_dv_e) * 0.0206;
            [*left_sample, *right_sample] = self
                .noise
                .output_decorrelated([input_sample_l, input_sample_r], precision);
        }
    }
}
