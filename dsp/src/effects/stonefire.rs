//! Stonefire · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Stonefire",
    "rsstfr",
    &[
        Parameter::new("Air", 0.5),
        Parameter::new("Fire", 0.5),
        Parameter::new("Stone", 0.5),
        Parameter::new("Range", 0.5),
    ],
);

const PV_AL1: usize = 0;
const PV_SL1: usize = 1;
const ACC_SL1: usize = 2;
const ACC2_SL1: usize = 3;
const PV_AL2: usize = 4;
const PV_SL2: usize = 5;
const ACC_SL2: usize = 6;
const ACC2_SL2: usize = 7;
const PV_AL3: usize = 8;
const PV_SL3: usize = 9;
const ACC_SL3: usize = 10;
const PV_AL4: usize = 11;
const PV_SL4: usize = 12;
const GNDAVG_L: usize = 13;
const OUT_AL: usize = 14;
const GAIN_AL: usize = 15;
const PV_AR1: usize = 16;
const PV_SR1: usize = 17;
const ACC_SR1: usize = 18;
const ACC2_SR1: usize = 19;
const PV_AR2: usize = 20;
const PV_SR2: usize = 21;
const ACC_SR2: usize = 22;
const ACC2_SR2: usize = 23;
const PV_AR3: usize = 24;
const PV_SR3: usize = 25;
const ACC_SR3: usize = 26;
const PV_AR4: usize = 27;
const PV_SR4: usize = 28;
const GNDAVG_R: usize = 29;
const OUT_AR: usize = 30;
const GAIN_AR: usize = 31;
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
    noise: crate::noise::Stereo,
    air: [f64; 32],
    kal: [f64; 22],
    treble_gain_a: f64,
    treble_gain_b: f64,
    mid_gain_a: f64,
    mid_gain_b: f64,
    bass_gain_a: f64,
    bass_gain_b: f64,
}

impl Default for State {
    fn default() -> Self {
        Self {
            noise: crate::noise::Stereo::default(),
            air: [0.0; 32],
            kal: [0.0; 22],
            treble_gain_a: 1.0,
            treble_gain_b: 1.0,
            mid_gain_a: 1.0,
            mid_gain_b: 1.0,
            bass_gain_a: 1.0,
            bass_gain_b: 1.0,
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
        let &[control_air, control_fire, control_stone, control_range] = params;
        let mut sample_frames = left.len() as i32;
        let in_frames_to_process: i32 = sample_frames;
        let overallscale = crate::math::scale(sample_rate);
        self.treble_gain_a = self.treble_gain_b;
        self.treble_gain_b = f64::from(control_air) * 2.0;
        self.mid_gain_a = self.mid_gain_b;
        self.mid_gain_b = f64::from(control_fire) * 2.0;
        self.bass_gain_a = self.bass_gain_b;
        self.bass_gain_b = f64::from(control_stone) * 2.0;
        let kalman: f64 = 1.0 - f64::powf(f64::from(control_range), 2.0);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            sample_frames -= 1;
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            let mut temp: f64 = f64::from(sample_frames) / f64::from(in_frames_to_process);
            let mut treble_gain: f64 =
                self.treble_gain_a * temp + self.treble_gain_b * (1.0 - temp);
            if treble_gain > 1.0 {
                treble_gain = f64::powf(treble_gain, 3.0 + f64::sqrt(overallscale));
            }
            if treble_gain < 1.0 {
                treble_gain = 1.0 - f64::powf(1.0 - treble_gain, 2.0);
            }
            let mut mid_gain: f64 = self.mid_gain_a * temp + self.mid_gain_b * (1.0 - temp);
            if mid_gain > 1.0 {
                mid_gain *= mid_gain;
            }
            if mid_gain < 1.0 {
                mid_gain = 1.0 - f64::powf(1.0 - mid_gain, 2.0);
            }
            let mut bass_gain: f64 = self.bass_gain_a * temp + self.bass_gain_b * (1.0 - temp);
            if bass_gain > 1.0 {
                bass_gain *= bass_gain;
            }
            if bass_gain < 1.0 {
                bass_gain = 1.0 - f64::powf(1.0 - bass_gain, 2.0);
            }
            self.air[PV_SL4] = self.air[PV_AL4] - self.air[PV_AL3];
            self.air[PV_SL3] = self.air[PV_AL3] - self.air[PV_AL2];
            self.air[PV_SL2] = self.air[PV_AL2] - self.air[PV_AL1];
            self.air[PV_SL1] = self.air[PV_AL1] - input_sample_l;
            self.air[ACC_SL3] = self.air[PV_SL4] - self.air[PV_SL3];
            self.air[ACC_SL2] = self.air[PV_SL3] - self.air[PV_SL2];
            self.air[ACC_SL1] = self.air[PV_SL2] - self.air[PV_SL1];
            self.air[ACC2_SL2] = self.air[ACC_SL3] - self.air[ACC_SL2];
            self.air[ACC2_SL1] = self.air[ACC_SL2] - self.air[ACC_SL1];
            self.air[OUT_AL] = -(self.air[PV_AL1] + self.air[PV_SL3] + self.air[ACC2_SL2]
                - (self.air[ACC2_SL2] + self.air[ACC2_SL1]) * 0.5);
            self.air[GAIN_AL] *= 0.5;
            self.air[GAIN_AL] += f64::abs(dry_sample_l - self.air[OUT_AL]) * 0.5;
            if self.air[GAIN_AL] > 0.3 * f64::sqrt(overallscale) {
                self.air[GAIN_AL] = 0.3 * f64::sqrt(overallscale);
            }
            self.air[PV_AL4] = self.air[PV_AL3];
            self.air[PV_AL3] = self.air[PV_AL2];
            self.air[PV_AL2] = self.air[PV_AL1];
            self.air[PV_AL1] = self.air[GAIN_AL] * self.air[OUT_AL] + dry_sample_l;
            let mut mid_l: f64 = dry_sample_l
                - (self.air[OUT_AL] * 0.5 + dry_sample_l * (0.457 - 0.017 * overallscale));
            temp = (mid_l + self.air[GNDAVG_L]) * 0.5;
            self.air[GNDAVG_L] = mid_l;
            mid_l = temp;
            let treble_l: f64 = dry_sample_l - mid_l;
            input_sample_l = mid_l;
            self.air[PV_SR4] = self.air[PV_AR4] - self.air[PV_AR3];
            self.air[PV_SR3] = self.air[PV_AR3] - self.air[PV_AR2];
            self.air[PV_SR2] = self.air[PV_AR2] - self.air[PV_AR1];
            self.air[PV_SR1] = self.air[PV_AR1] - input_sample_r;
            self.air[ACC_SR3] = self.air[PV_SR4] - self.air[PV_SR3];
            self.air[ACC_SR2] = self.air[PV_SR3] - self.air[PV_SR2];
            self.air[ACC_SR1] = self.air[PV_SR2] - self.air[PV_SR1];
            self.air[ACC2_SR2] = self.air[ACC_SR3] - self.air[ACC_SR2];
            self.air[ACC2_SR1] = self.air[ACC_SR2] - self.air[ACC_SR1];
            self.air[OUT_AR] = -(self.air[PV_AR1] + self.air[PV_SR3] + self.air[ACC2_SR2]
                - (self.air[ACC2_SR2] + self.air[ACC2_SR1]) * 0.5);
            self.air[GAIN_AR] *= 0.5;
            self.air[GAIN_AR] += f64::abs(dry_sample_r - self.air[OUT_AR]) * 0.5;
            if self.air[GAIN_AR] > 0.3 * f64::sqrt(overallscale) {
                self.air[GAIN_AR] = 0.3 * f64::sqrt(overallscale);
            }
            self.air[PV_AR4] = self.air[PV_AR3];
            self.air[PV_AR3] = self.air[PV_AR2];
            self.air[PV_AR2] = self.air[PV_AR1];
            self.air[PV_AR1] = self.air[GAIN_AR] * self.air[OUT_AR] + dry_sample_r;
            let mut mid_r: f64 = dry_sample_r
                - (self.air[OUT_AR] * 0.5 + dry_sample_r * (0.457 - 0.017 * overallscale));
            temp = (mid_r + self.air[GNDAVG_R]) * 0.5;
            self.air[GNDAVG_R] = mid_r;
            mid_r = temp;
            let treble_r: f64 = dry_sample_r - mid_r;
            input_sample_r = mid_r;
            temp = {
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
            let bass_l: f64 = self.kal[KAL_OUT_L] * 0.777;
            mid_l -= bass_l;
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
            let bass_r: f64 = self.kal[KAL_OUT_R] * 0.777;
            mid_r -= bass_r;
            input_sample_l = bass_l * bass_gain + mid_l * mid_gain + treble_l * treble_gain;
            input_sample_r = bass_r * bass_gain + mid_r * mid_gain + treble_r * treble_gain;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
