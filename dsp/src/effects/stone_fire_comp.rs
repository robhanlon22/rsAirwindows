//! StoneFireComp · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "StoneFireComp",
    "rsstfc",
    &[
        Parameter::new("Fire Th", 1.0),
        Parameter::new("Attack", 0.5),
        Parameter::new("Release", 0.5),
        Parameter::new("Fire", 0.5),
        Parameter::new("StoneTh", 1.0),
        Parameter::new("Attack", 0.5),
        Parameter::new("Release", 0.5),
        Parameter::new("Stone", 0.5),
        Parameter::new("Range", 0.5),
        Parameter::new("Ratio", 1.0),
    ],
);

const PREV_SAMP_L1: usize = 0;
const PREV_SLEW_L1: usize = 1;
const ACC_SLEW_L1: usize = 2;
const PREV_SAMP_L2: usize = 3;
const PREV_SLEW_L2: usize = 4;
const ACC_SLEW_L2: usize = 5;
const PREV_SAMP_L3: usize = 6;
const PREV_SLEW_L3: usize = 7;
const ACC_SLEW_L3: usize = 8;
const KAL_GAIN_L: usize = 9;
const KAL_OUT_L: usize = 10;
const PREV_SAMP_R1: usize = 11;
const PREV_SLEW_R1: usize = 12;
const ACC_SLEW_R1: usize = 13;
const PREV_SAMP_R2: usize = 14;
const PREV_SLEW_R2: usize = 15;
const ACC_SLEW_R2: usize = 16;
const PREV_SAMP_R3: usize = 17;
const PREV_SLEW_R3: usize = 18;
const ACC_SLEW_R3: usize = 19;
const KAL_GAIN_R: usize = 20;
const KAL_OUT_R: usize = 21;
#[derive(Debug)]
struct State {
    kal: [f64; 22],
    fire_comp_l: f64,
    fire_comp_r: f64,
    stone_comp_l: f64,
    stone_comp_r: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            kal: [0.0; 22],
            fire_comp_l: 1.0,
            fire_comp_r: 1.0,
            stone_comp_l: 1.0,
            stone_comp_r: 1.0,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<10> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_fire_th, control_attack, control_release, control_fire, control_stone_th, control_attack5, control_release6, control_stone, control_range, control_ratio] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let comp_f_thresh = f64::powf(f64::from(control_fire_th), 4.0);
        let comp_f_attack: f64 =
            1.0 / ((f64::powf(f64::from(control_attack), 3.0) * 5000.0 + 500.0) * overallscale);
        let comp_f_release: f64 =
            1.0 / ((f64::powf(f64::from(control_release), 5.0) * 50000.0 + 500.0) * overallscale);
        let mut fire_gain = f64::from(control_fire) * 2.0;
        fire_gain = f64::powf(fire_gain, 3.0);
        let mut fire_pad: f64 = fire_gain;
        if fire_pad > 1.0 {
            fire_pad = 1.0;
        }
        let comp_s_thresh = f64::powf(f64::from(control_stone_th), 4.0);
        let comp_s_attack: f64 =
            1.0 / ((f64::powf(f64::from(control_attack5), 3.0) * 5000.0 + 500.0) * overallscale);
        let comp_s_release: f64 =
            1.0 / ((f64::powf(f64::from(control_release6), 5.0) * 50000.0 + 500.0) * overallscale);
        let mut stone_gain = f64::from(control_stone) * 2.0;
        stone_gain = f64::powf(stone_gain, 3.0);
        let mut stone_pad: f64 = stone_gain;
        if stone_pad > 1.0 {
            stone_pad = 1.0;
        }
        let kalman: f64 = 1.0 - f64::powf(f64::from(control_range), 2.0) / overallscale;
        let comp_ratio: f64 = 1.0 - f64::powf(1.0 - f64::from(control_ratio), 2.0);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut fire_l: f64 = input_sample_l;
            let mut temp: f64 = {
                input_sample_l = input_sample_l * (1.0 - kalman) * 0.777;
                input_sample_l
            };
            input_sample_l *= 1.0 - kalman;
            self.kal[PREV_SLEW_L3] += self.kal[PREV_SAMP_L3] - self.kal[PREV_SAMP_L2];
            self.kal[PREV_SLEW_L3] *= 0.5;
            self.kal[PREV_SLEW_L2] += self.kal[PREV_SAMP_L2] - self.kal[PREV_SAMP_L1];
            self.kal[PREV_SLEW_L2] *= 0.5;
            self.kal[PREV_SLEW_L1] += self.kal[PREV_SAMP_L1] - input_sample_l;
            self.kal[PREV_SLEW_L1] *= 0.5;
            self.kal[ACC_SLEW_L2] += self.kal[PREV_SLEW_L3] - self.kal[PREV_SLEW_L2];
            self.kal[ACC_SLEW_L2] *= 0.5;
            self.kal[ACC_SLEW_L1] += self.kal[PREV_SLEW_L2] - self.kal[PREV_SLEW_L1];
            self.kal[ACC_SLEW_L1] *= 0.5;
            self.kal[ACC_SLEW_L3] += self.kal[ACC_SLEW_L2] - self.kal[ACC_SLEW_L1];
            self.kal[ACC_SLEW_L3] *= 0.5;
            self.kal[KAL_OUT_L] +=
                self.kal[PREV_SAMP_L1] + self.kal[PREV_SLEW_L2] + self.kal[ACC_SLEW_L3];
            self.kal[KAL_OUT_L] *= 0.5;
            self.kal[KAL_GAIN_L] += f64::abs(temp - self.kal[KAL_OUT_L]) * kalman * 8.0;
            self.kal[KAL_GAIN_L] *= 0.5;
            if self.kal[KAL_GAIN_L] > kalman * 0.5 {
                self.kal[KAL_GAIN_L] = kalman * 0.5;
            }
            self.kal[KAL_OUT_L] += temp * (1.0 - (0.68 + kalman * 0.157));
            self.kal[PREV_SAMP_L3] = self.kal[PREV_SAMP_L2];
            self.kal[PREV_SAMP_L2] = self.kal[PREV_SAMP_L1];
            self.kal[PREV_SAMP_L1] =
                self.kal[KAL_GAIN_L] * self.kal[KAL_OUT_L] + (1.0 - self.kal[KAL_GAIN_L]) * temp;
            self.kal[PREV_SAMP_L1] = self.kal[PREV_SAMP_L1].clamp(-1.0, 1.0);
            let mut stone_l: f64 = self.kal[KAL_OUT_L] * 0.777;
            fire_l -= stone_l;
            let mut fire_r: f64 = input_sample_r;
            temp = {
                input_sample_r = input_sample_r * (1.0 - kalman) * 0.777;
                input_sample_r
            };
            input_sample_r *= 1.0 - kalman;
            self.kal[PREV_SLEW_R3] += self.kal[PREV_SAMP_R3] - self.kal[PREV_SAMP_R2];
            self.kal[PREV_SLEW_R3] *= 0.5;
            self.kal[PREV_SLEW_R2] += self.kal[PREV_SAMP_R2] - self.kal[PREV_SAMP_R1];
            self.kal[PREV_SLEW_R2] *= 0.5;
            self.kal[PREV_SLEW_R1] += self.kal[PREV_SAMP_R1] - input_sample_r;
            self.kal[PREV_SLEW_R1] *= 0.5;
            self.kal[ACC_SLEW_R2] += self.kal[PREV_SLEW_R3] - self.kal[PREV_SLEW_R2];
            self.kal[ACC_SLEW_R2] *= 0.5;
            self.kal[ACC_SLEW_R1] += self.kal[PREV_SLEW_R2] - self.kal[PREV_SLEW_R1];
            self.kal[ACC_SLEW_R1] *= 0.5;
            self.kal[ACC_SLEW_R3] += self.kal[ACC_SLEW_R2] - self.kal[ACC_SLEW_R1];
            self.kal[ACC_SLEW_R3] *= 0.5;
            self.kal[KAL_OUT_R] +=
                self.kal[PREV_SAMP_R1] + self.kal[PREV_SLEW_R2] + self.kal[ACC_SLEW_R3];
            self.kal[KAL_OUT_R] *= 0.5;
            self.kal[KAL_GAIN_R] += f64::abs(temp - self.kal[KAL_OUT_R]) * kalman * 8.0;
            self.kal[KAL_GAIN_R] *= 0.5;
            if self.kal[KAL_GAIN_R] > kalman * 0.5 {
                self.kal[KAL_GAIN_R] = kalman * 0.5;
            }
            self.kal[KAL_OUT_R] += temp * (1.0 - (0.68 + kalman * 0.157));
            self.kal[PREV_SAMP_R3] = self.kal[PREV_SAMP_R2];
            self.kal[PREV_SAMP_R2] = self.kal[PREV_SAMP_R1];
            self.kal[PREV_SAMP_R1] =
                self.kal[KAL_GAIN_R] * self.kal[KAL_OUT_R] + (1.0 - self.kal[KAL_GAIN_R]) * temp;
            self.kal[PREV_SAMP_R1] = self.kal[PREV_SAMP_R1].clamp(-1.0, 1.0);
            let mut stone_r: f64 = self.kal[KAL_OUT_R] * 0.777;
            fire_r -= stone_r;
            if f64::abs(fire_l) > comp_f_thresh {
                self.fire_comp_l -= self.fire_comp_l * comp_f_attack;
                self.fire_comp_l += comp_f_thresh / f64::abs(fire_l) * comp_f_attack;
            } else {
                self.fire_comp_l = self.fire_comp_l * (1.0 - comp_f_release) + comp_f_release;
            }
            if f64::abs(fire_r) > comp_f_thresh {
                self.fire_comp_r -= self.fire_comp_r * comp_f_attack;
                self.fire_comp_r += comp_f_thresh / f64::abs(fire_r) * comp_f_attack;
            } else {
                self.fire_comp_r = self.fire_comp_r * (1.0 - comp_f_release) + comp_f_release;
            }
            if self.fire_comp_l > self.fire_comp_r {
                self.fire_comp_l -= self.fire_comp_l * comp_f_attack;
            }
            if self.fire_comp_r > self.fire_comp_l {
                self.fire_comp_r -= self.fire_comp_r * comp_f_attack;
            }
            self.fire_comp_l = self.fire_comp_l.clamp(0.0, 1.0);
            self.fire_comp_r = self.fire_comp_r.clamp(0.0, 1.0);
            fire_l *= (1.0 - comp_ratio) * fire_pad + self.fire_comp_l * comp_ratio * fire_gain;
            fire_r *= (1.0 - comp_ratio) * fire_pad + self.fire_comp_r * comp_ratio * fire_gain;
            if f64::abs(stone_l) > comp_s_thresh {
                self.stone_comp_l -= self.stone_comp_l * comp_s_attack;
                self.stone_comp_l += comp_s_thresh / f64::abs(stone_l) * comp_s_attack;
            } else {
                self.stone_comp_l = self.stone_comp_l * (1.0 - comp_s_release) + comp_s_release;
            }
            if f64::abs(stone_r) > comp_s_thresh {
                self.stone_comp_r -= self.stone_comp_r * comp_s_attack;
                self.stone_comp_r += comp_s_thresh / f64::abs(stone_r) * comp_s_attack;
            } else {
                self.stone_comp_r = self.stone_comp_r * (1.0 - comp_s_release) + comp_s_release;
            }
            if self.stone_comp_l > self.stone_comp_r {
                self.stone_comp_l -= self.stone_comp_l * comp_s_attack;
            }
            if self.stone_comp_r > self.stone_comp_l {
                self.stone_comp_r -= self.stone_comp_r * comp_s_attack;
            }
            self.stone_comp_l = self.stone_comp_l.clamp(0.0, 1.0);
            self.stone_comp_r = self.stone_comp_r.clamp(0.0, 1.0);
            stone_l *= (1.0 - comp_ratio) * stone_pad + self.stone_comp_l * comp_ratio * stone_gain;
            stone_r *= (1.0 - comp_ratio) * stone_pad + self.stone_comp_r * comp_ratio * stone_gain;
            input_sample_l = stone_l + fire_l;
            input_sample_r = stone_r + fire_r;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
