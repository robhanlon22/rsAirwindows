//! PunchyDeluxe2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PunchyDeluxe2",
    "rspdx2",
    &[
        Parameter::new("Top", 0.5),
        Parameter::new("Fizz", 0.5),
        Parameter::new("Pick", 0.5),
        Parameter::new("Satan", 0.5),
        Parameter::new("Danger", 0.5),
        Parameter::new("Crtical", 0.5),
        Parameter::new("H Meat", 0.5),
        Parameter::new("L Meat", 0.5),
        Parameter::new("Swing", 0.5),
        Parameter::new("Bottom", 0.5),
    ],
)
.with_latency(1);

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
    bip: Box<[[f64; 10]]>,
    bop: [f64; 16],
    ang_sl: Box<[[f64; 17]]>,
    ang_al: Box<[[f64; 17]]>,
    ang_sr: Box<[[f64; 17]]>,
    ang_ar: Box<[[f64; 17]]>,
    ang_g: [f64; 17],
    last_sample_l: f64,
    intermediate_l: [f64; 16],
    was_pos_clip_l: bool,
    was_neg_clip_l: bool,
    last_sample_r: f64,
    intermediate_r: [f64; 16],
    was_pos_clip_r: bool,
    was_neg_clip_r: bool,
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
            bip: crate::buffer(old.as_deref_mut().map(|s| &mut s.bip), [0.0; 10], 16),
            bop: [0.0; 16],
            ang_sl: crate::buffer(old.as_deref_mut().map(|s| &mut s.ang_sl), [0.0; 17], 10),
            ang_al: crate::buffer(old.as_deref_mut().map(|s| &mut s.ang_al), [0.0; 17], 10),
            ang_sr: crate::buffer(old.as_deref_mut().map(|s| &mut s.ang_sr), [0.0; 17], 10),
            ang_ar: crate::buffer(old.map(|s| &mut s.ang_ar), [0.0; 17], 10),
            ang_g: [0.0; 17],
            last_sample_l: 0.0,
            intermediate_l: [0.0; 16],
            was_pos_clip_l: false,
            was_neg_clip_l: false,
            last_sample_r: 0.0,
            intermediate_r: [0.0; 16],
            was_pos_clip_r: false,
            was_neg_clip_r: false,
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
        let &[control_top, control_fizz, control_pick, control_satan, control_danger, control_crtical, control_h_meat, control_l_meat, control_swing, control_bottom] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let mut spacing: i32 = f64::floor(overallscale) as i32;
        spacing = spacing.clamp(1, 16);
        self.ang_g[0] = 1.0;
        self.ang_g[1] = f64::from(control_top) + 0.5;
        self.ang_g[10] = f64::from(control_bottom) + 0.5;
        let step_value: f64 = (self.ang_g[10] - self.ang_g[1]) * 0.1;
        {
            let mut y: i32 = 1;
            while y < 15 {
                self.ang_g[y as usize] = f64::max(self.ang_g[1] + step_value * f64::from(y), 0.0);
                y += 1;
            }
        }
        let mut drive: f64 = self.ang_g[1];
        self.ang_g[2] *= f64::from(control_fizz) + 0.5;
        if drive < self.ang_g[2] {
            drive = self.ang_g[2];
        }
        self.ang_g[3] *= f64::from(control_pick) + 0.5;
        if drive < self.ang_g[3] {
            drive = self.ang_g[3];
        }
        self.ang_g[4] *= f64::from(control_satan) + 0.5;
        if drive < self.ang_g[4] {
            drive = self.ang_g[4];
        }
        self.ang_g[5] *= f64::from(control_danger) + 0.5;
        if drive < self.ang_g[5] {
            drive = self.ang_g[5];
        }
        self.ang_g[6] *= f64::from(control_crtical) + 0.5;
        if drive < self.ang_g[6] {
            drive = self.ang_g[6];
        }
        self.ang_g[7] *= f64::from(control_h_meat) + 0.5;
        if drive < self.ang_g[7] {
            drive = self.ang_g[7];
        }
        self.ang_g[8] *= f64::from(control_l_meat) + 0.5;
        if drive < self.ang_g[8] {
            drive = self.ang_g[8];
        }
        self.ang_g[9] *= f64::from(control_swing) + 0.5;
        if drive < self.ang_g[9] {
            drive = self.ang_g[9];
        }
        let tune: f64 = 0.618 + overallscale * 0.0055;
        let pad = f64::sqrt(1.0 / drive);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            {
                let mut x: i32 = 0;
                while x < 9 {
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
                    let mut fr: f64 = 0.92 / overallscale + overallscale * 0.01;
                    let mut band: f64 = input_sample_l;
                    input_sample_l = 0.0;
                    for y in 0i32..14 {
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
                    input_sample_l += band * self.ang_g[14];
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
                    fr = 0.92 / overallscale + overallscale * 0.01;
                    band = input_sample_r;
                    input_sample_r = 0.0;
                    for y in 0i32..14 {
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
                    input_sample_r += band * self.ang_g[14];
                    x += 1;
                }
            }
            if pad < 1.0 {
                input_sample_l *= pad;
                input_sample_r *= pad;
            }
            let mut bop_delta: f64 = input_sample_l;
            input_sample_l = input_sample_l.clamp(-4.0, 4.0);
            if self.was_pos_clip_l {
                if input_sample_l < self.last_sample_l {
                    self.last_sample_l = 0.7058208 + input_sample_l * 0.2609148;
                } else {
                    self.last_sample_l = 0.2491717 + self.last_sample_l * 0.7390851;
                }
            }
            self.was_pos_clip_l = false;
            if input_sample_l > 0.9549925859 {
                self.was_pos_clip_l = true;
                input_sample_l = 0.7058208 + self.last_sample_l * 0.2609148;
            }
            if self.was_neg_clip_l {
                if input_sample_l > self.last_sample_l {
                    self.last_sample_l = -0.7058208 + input_sample_l * 0.2609148;
                } else {
                    self.last_sample_l = -0.2491717 + self.last_sample_l * 0.7390851;
                }
            }
            self.was_neg_clip_l = false;
            if input_sample_l < -0.9549925859 {
                self.was_neg_clip_l = true;
                input_sample_l = -0.7058208 + self.last_sample_l * 0.2609148;
            }
            self.intermediate_l[spacing as usize] = input_sample_l;
            input_sample_l = self.last_sample_l;
            {
                let mut x: i32 = spacing;
                while x > 0 {
                    self.intermediate_l[(x - 1) as usize] = self.intermediate_l[x as usize];
                    x -= 1;
                }
            }
            self.last_sample_l = self.intermediate_l[0];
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
            input_sample_r = input_sample_r.clamp(-4.0, 4.0);
            if self.was_pos_clip_r {
                if input_sample_r < self.last_sample_r {
                    self.last_sample_r = 0.7058208 + input_sample_r * 0.2609148;
                } else {
                    self.last_sample_r = 0.2491717 + self.last_sample_r * 0.7390851;
                }
            }
            self.was_pos_clip_r = false;
            if input_sample_r > 0.9549925859 {
                self.was_pos_clip_r = true;
                input_sample_r = 0.7058208 + self.last_sample_r * 0.2609148;
            }
            if self.was_neg_clip_r {
                if input_sample_r > self.last_sample_r {
                    self.last_sample_r = -0.7058208 + input_sample_r * 0.2609148;
                } else {
                    self.last_sample_r = -0.2491717 + self.last_sample_r * 0.7390851;
                }
            }
            self.was_neg_clip_r = false;
            if input_sample_r < -0.9549925859 {
                self.was_neg_clip_r = true;
                input_sample_r = -0.7058208 + self.last_sample_r * 0.2609148;
            }
            self.intermediate_r[spacing as usize] = input_sample_r;
            input_sample_r = self.last_sample_r;
            {
                let mut x: i32 = spacing;
                while x > 0 {
                    self.intermediate_r[(x - 1) as usize] = self.intermediate_r[x as usize];
                    x -= 1;
                }
            }
            self.last_sample_r = self.intermediate_r[0];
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
            if pad < 1.0 {
                input_sample_l *= pad;
                input_sample_r *= pad;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output_decorrelated([input_sample_l, input_sample_r], precision);
        }
    }
}
