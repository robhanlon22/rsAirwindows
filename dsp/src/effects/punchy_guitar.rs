//! PunchyGuitar · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PunchyGuitar",
    "rspugt",
    &[
        Parameter::new("Drive", 0.7),
        Parameter::new("Presnce", 0.1),
        Parameter::new("High", 0.8),
        Parameter::new("Mid", 0.6),
        Parameter::new("Low", 0.4),
        Parameter::new("Sub", 0.1),
        Parameter::new("HSpeakr", 0.8),
        Parameter::new("LSpeakr", 0.5),
        Parameter::new("Gate", 0.0),
        Parameter::new("Output", 0.3),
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
    bip: Box<[[f64; 18]]>,
    ang_sl: Box<[[f64; 12]]>,
    ang_al: Box<[[f64; 12]]>,
    iir_h_position_l: [f64; 37],
    iir_h_angle_l: [f64; 37],
    iir_b_position_l: [f64; 37],
    iir_b_angle_l: [f64; 37],
    was_negative_l: bool,
    zero_cross_l: i32,
    gateroller_l: f64,
    gate_l: f64,
    ang_sr: Box<[[f64; 12]]>,
    ang_ar: Box<[[f64; 12]]>,
    iir_h_position_r: [f64; 37],
    iir_h_angle_r: [f64; 37],
    iir_b_position_r: [f64; 37],
    iir_b_angle_r: [f64; 37],
    was_negative_r: bool,
    zero_cross_r: i32,
    gateroller_r: f64,
    gate_r: f64,
    ang_g: [f64; 12],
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
            bip: crate::buffer(old.as_deref_mut().map(|s| &mut s.bip), [0.0; 18], 16),
            ang_sl: crate::buffer(old.as_deref_mut().map(|s| &mut s.ang_sl), [0.0; 12], 18),
            ang_al: crate::buffer(old.as_deref_mut().map(|s| &mut s.ang_al), [0.0; 12], 18),
            iir_h_position_l: [0.0; 37],
            iir_h_angle_l: [0.0; 37],
            iir_b_position_l: [0.0; 37],
            iir_b_angle_l: [0.0; 37],
            was_negative_l: false,
            zero_cross_l: 0,
            gateroller_l: 0.0,
            gate_l: 0.0,
            ang_sr: crate::buffer(old.as_deref_mut().map(|s| &mut s.ang_sr), [0.0; 12], 18),
            ang_ar: crate::buffer(old.map(|s| &mut s.ang_ar), [0.0; 12], 18),
            iir_h_position_r: [0.0; 37],
            iir_h_angle_r: [0.0; 37],
            iir_b_position_r: [0.0; 37],
            iir_b_angle_r: [0.0; 37],
            was_negative_r: false,
            zero_cross_r: 0,
            gateroller_r: 0.0,
            gate_r: 0.0,
            ang_g: [0.0; 12],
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
        let &[control_drive, control_presnce, control_high, control_mid, control_low, control_sub, control_h_speakr, control_l_speakr, control_gate, control_output] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let drive = f64::from(control_drive) + 0.618033988749894;
        self.ang_g[0] = f64::sqrt(f64::from(control_presnce) * 2.0);
        self.ang_g[2] = f64::sqrt(f64::from(control_high) * 2.0);
        self.ang_g[4] = f64::sqrt(f64::from(control_mid) * 2.0);
        self.ang_g[6] = f64::sqrt(f64::from(control_low) * 2.0);
        self.ang_g[8] = f64::sqrt(f64::from(control_sub) * 2.0);
        self.ang_g[1] = (self.ang_g[0] + self.ang_g[2]) * 0.5;
        self.ang_g[3] = (self.ang_g[2] + self.ang_g[4]) * 0.5;
        self.ang_g[5] = (self.ang_g[4] + self.ang_g[6]) * 0.5;
        self.ang_g[7] = (self.ang_g[6] + self.ang_g[8]) * 0.5;
        self.ang_g[9] = self.ang_g[8];
        let poles: i32 = (drive * 10.0) as i32;
        let h_freq = f64::powf(f64::from(control_h_speakr), overallscale);
        let l_freq = f64::powf(f64::from(control_l_speakr), overallscale + 3.0);
        let onthreshold = f64::powf(f64::from(control_gate), 3.0) / 3.0 + 0.00018;
        let offthreshold: f64 = onthreshold * 1.1;
        let release: f64 = 0.028331119964586;
        let absmax: f64 = 220.9;
        let output = f64::from(control_output);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            if input_sample_l > 0.0 {
                if self.was_negative_l {
                    self.zero_cross_l = (absmax * 0.3) as i32;
                }
                self.was_negative_l = false;
            } else {
                self.zero_cross_l = i32::wrapping_add(self.zero_cross_l, 1);
                self.was_negative_l = true;
            }
            if f64::from(self.zero_cross_l) > absmax {
                self.zero_cross_l = absmax as i32;
            }
            if self.gate_l == 0.0 {
                if f64::abs(input_sample_l) > onthreshold {
                    if self.gateroller_l == 0.0 {
                        self.gateroller_l = f64::from(self.zero_cross_l);
                    } else {
                        self.gateroller_l -= release;
                    }
                } else {
                    self.gateroller_l -= release;
                }
            } else if f64::abs(input_sample_l) > offthreshold {
                if self.gateroller_l < f64::from(self.zero_cross_l) {
                    self.gateroller_l = f64::from(self.zero_cross_l);
                } else {
                    self.gateroller_l -= release;
                }
            } else {
                self.gateroller_l -= release;
            }
            if self.gateroller_l < 0.0 {
                self.gateroller_l = 0.0;
            }
            {
                let mut x: i32 = 0;
                while x < poles {
                    let mut fr: f64 = 0.9 / overallscale;
                    let mut band: f64 = input_sample_l;
                    input_sample_l = 0.0;
                    for y in 0i32..9 {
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
                        fr *= 0.618033988749894;
                    }
                    input_sample_l += band * self.ang_g[9];
                    input_sample_l *= drive;
                    let bip_delta: f64 = input_sample_l;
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
                    let bip_dv_e: f64 =
                        self.bip[BIP_PV_LD][x as usize] - self.bip[BIP_DV_LD][x as usize];
                    self.bip[BIP_PV_LD][x as usize] = self.bip[BIP_DV_LD][x as usize];
                    input_sample_l *= 1.0
                        + f64::abs(self.bip[BIP_DV_LC][x as usize]) * 0.0618
                        + f64::abs(self.bip[BIP_DV_LD][x as usize]) * -0.05982
                        + f64::abs(bip_dv_e) * 0.0206;
                    x += 1;
                }
            }
            if self.gateroller_l < 1.0 {
                self.gate_l = self.gateroller_l;
                let bridgerectifier: f64 = 1.0 - f64::cos(f64::abs(input_sample_l));
                if input_sample_l > 0.0 {
                    input_sample_l =
                        input_sample_l * self.gate_l + bridgerectifier * (1.0 - self.gate_l);
                } else {
                    input_sample_l =
                        input_sample_l * self.gate_l - bridgerectifier * (1.0 - self.gate_l);
                }
                if self.gate_l == 0.0 {
                    input_sample_l = 0.0;
                }
            } else {
                self.gate_l = 1.0;
            }
            let mut low_sample: f64 = input_sample_l;
            {
                let mut count: i32 = 0;
                while f64::from(count) < 3.0 + l_freq * 32.0 {
                    self.iir_b_angle_l[count as usize] = self.iir_b_angle_l[count as usize]
                        * (1.0 - l_freq)
                        + (low_sample - self.iir_b_position_l[count as usize]) * l_freq;
                    low_sample = (self.iir_b_position_l[count as usize]
                        + self.iir_b_angle_l[count as usize] * l_freq)
                        * (1.0 - l_freq)
                        + low_sample * l_freq;
                    self.iir_b_position_l[count as usize] = (self.iir_b_position_l[count as usize]
                        + self.iir_b_angle_l[count as usize] * l_freq)
                        * (1.0 - l_freq)
                        + low_sample * l_freq;
                    input_sample_l -= low_sample * (1.0 / (3.0 + l_freq * 32.0));
                    count += 1;
                }
            }
            {
                let mut count: i32 = 0;
                while f64::from(count) < 3.0 + h_freq * 32.0 {
                    self.iir_h_angle_l[count as usize] = self.iir_h_angle_l[count as usize]
                        * (1.0 - h_freq)
                        + (input_sample_l - self.iir_h_position_l[count as usize]) * h_freq;
                    input_sample_l = (self.iir_h_position_l[count as usize]
                        + self.iir_h_angle_l[count as usize] * h_freq)
                        * (1.0 - h_freq)
                        + input_sample_l * h_freq;
                    self.iir_h_position_l[count as usize] = (self.iir_h_position_l[count as usize]
                        + self.iir_h_angle_l[count as usize] * h_freq)
                        * (1.0 - h_freq)
                        + input_sample_l * h_freq;
                    count += 1;
                }
            }
            input_sample_l *= output;
            if input_sample_r > 0.0 {
                if self.was_negative_r {
                    self.zero_cross_r = (absmax * 0.3) as i32;
                }
                self.was_negative_r = false;
            } else {
                self.zero_cross_r = i32::wrapping_add(self.zero_cross_r, 1);
                self.was_negative_r = true;
            }
            if f64::from(self.zero_cross_r) > absmax {
                self.zero_cross_r = absmax as i32;
            }
            if self.gate_r == 0.0 {
                if f64::abs(input_sample_r) > onthreshold {
                    if self.gateroller_r == 0.0 {
                        self.gateroller_r = f64::from(self.zero_cross_r);
                    } else {
                        self.gateroller_r -= release;
                    }
                } else {
                    self.gateroller_r -= release;
                }
            } else if f64::abs(input_sample_r) > offthreshold {
                if self.gateroller_r < f64::from(self.zero_cross_r) {
                    self.gateroller_r = f64::from(self.zero_cross_r);
                } else {
                    self.gateroller_r -= release;
                }
            } else {
                self.gateroller_r -= release;
            }
            if self.gateroller_r < 0.0 {
                self.gateroller_r = 0.0;
            }
            {
                let mut x: i32 = 0;
                while x < poles {
                    let mut fr: f64 = 0.9 / overallscale;
                    let mut band: f64 = input_sample_r;
                    input_sample_r = 0.0;
                    for y in 0i32..9 {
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
                        fr *= 0.618033988749894;
                    }
                    input_sample_r += band * self.ang_g[9];
                    input_sample_r *= drive;
                    let bip_delta: f64 = input_sample_r;
                    input_sample_r = input_sample_r
                        .clamp(-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2);
                    let mut x_: f64 = input_sample_r;
                    x_ *= x_;
                    let mut temp: f64 = input_sample_r * x_;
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
                    let bip_dv_e: f64 =
                        self.bip[BIP_PV_RD][x as usize] - self.bip[BIP_DV_RD][x as usize];
                    self.bip[BIP_PV_RD][x as usize] = self.bip[BIP_DV_RD][x as usize];
                    input_sample_r *= 1.0
                        + f64::abs(self.bip[BIP_DV_RC][x as usize]) * 0.0618
                        + f64::abs(self.bip[BIP_DV_RD][x as usize]) * -0.05982
                        + f64::abs(bip_dv_e) * 0.0206;
                    x += 1;
                }
            }
            if self.gateroller_r < 1.0 {
                self.gate_r = self.gateroller_r;
                let bridgerectifier: f64 = 1.0 - f64::cos(f64::abs(input_sample_r));
                if input_sample_r > 0.0 {
                    input_sample_r =
                        input_sample_r * self.gate_r + bridgerectifier * (1.0 - self.gate_r);
                } else {
                    input_sample_r =
                        input_sample_r * self.gate_r - bridgerectifier * (1.0 - self.gate_r);
                }
                if self.gate_r == 0.0 {
                    input_sample_r = 0.0;
                }
            } else {
                self.gate_r = 1.0;
            }
            low_sample = input_sample_r;
            {
                let mut count: i32 = 0;
                while f64::from(count) < 3.0 + l_freq * 32.0 {
                    self.iir_b_angle_r[count as usize] = self.iir_b_angle_r[count as usize]
                        * (1.0 - l_freq)
                        + (low_sample - self.iir_b_position_r[count as usize]) * l_freq;
                    low_sample = (self.iir_b_position_r[count as usize]
                        + self.iir_b_angle_r[count as usize] * l_freq)
                        * (1.0 - l_freq)
                        + low_sample * l_freq;
                    self.iir_b_position_r[count as usize] = (self.iir_b_position_r[count as usize]
                        + self.iir_b_angle_r[count as usize] * l_freq)
                        * (1.0 - l_freq)
                        + low_sample * l_freq;
                    input_sample_r -= low_sample * (1.0 / (3.0 + l_freq * 32.0));
                    count += 1;
                }
            }
            {
                let mut count: i32 = 0;
                while f64::from(count) < 3.0 + h_freq * 32.0 {
                    self.iir_h_angle_r[count as usize] = self.iir_h_angle_r[count as usize]
                        * (1.0 - h_freq)
                        + (input_sample_r - self.iir_h_position_r[count as usize]) * h_freq;
                    input_sample_r = (self.iir_h_position_r[count as usize]
                        + self.iir_h_angle_r[count as usize] * h_freq)
                        * (1.0 - h_freq)
                        + input_sample_r * h_freq;
                    self.iir_h_position_r[count as usize] = (self.iir_h_position_r[count as usize]
                        + self.iir_h_angle_r[count as usize] * h_freq)
                        * (1.0 - h_freq)
                        + input_sample_r * h_freq;
                    count += 1;
                }
            }
            input_sample_r *= output;
            [*left_sample, *right_sample] = self
                .noise
                .output_decorrelated([input_sample_l, input_sample_r], precision);
        }
    }
}
