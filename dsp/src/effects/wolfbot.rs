//! Wolfbot · Airwindows (MIT)
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>("Wolfbot", "rswolf", &[]);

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
#[derive(Debug, Default)]
struct State {
    k_hp: [f64; 22],
    k_lp: [f64; 22],
    noise: crate::noise::Stereo,
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let overallscale = crate::math::scale(sample_rate);
        let kal_hp: f64 = 1.0 - 0.004225 / overallscale;
        let kal_lp: f64 = 1.0 - 0.954529 / overallscale;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            let mut dry_kal: f64 = {
                input_sample_l = input_sample_l * (1.0 - kal_hp) * 0.777;
                input_sample_l
            };
            input_sample_l *= 1.0 - kal_hp;
            self.k_hp[PREV_SLEW_L3] += self.k_hp[PREV_SAMP_L3] - self.k_hp[PREV_SAMP_L2];
            self.k_hp[PREV_SLEW_L3] *= 0.5;
            self.k_hp[PREV_SLEW_L2] += self.k_hp[PREV_SAMP_L2] - self.k_hp[PREV_SAMP_L1];
            self.k_hp[PREV_SLEW_L2] *= 0.5;
            self.k_hp[PREV_SLEW_L1] += self.k_hp[PREV_SAMP_L1] - input_sample_l;
            self.k_hp[PREV_SLEW_L1] *= 0.5;
            self.k_hp[ACC_SLEW_L2] += self.k_hp[PREV_SLEW_L3] - self.k_hp[PREV_SLEW_L2];
            self.k_hp[ACC_SLEW_L2] *= 0.5;
            self.k_hp[ACC_SLEW_L1] += self.k_hp[PREV_SLEW_L2] - self.k_hp[PREV_SLEW_L1];
            self.k_hp[ACC_SLEW_L1] *= 0.5;
            self.k_hp[ACC_SLEW_L3] += self.k_hp[ACC_SLEW_L2] - self.k_hp[ACC_SLEW_L1];
            self.k_hp[ACC_SLEW_L3] *= 0.5;
            self.k_hp[KAL_OUT_L] +=
                self.k_hp[PREV_SAMP_L1] + self.k_hp[PREV_SLEW_L2] + self.k_hp[ACC_SLEW_L3];
            self.k_hp[KAL_OUT_L] *= 0.5;
            self.k_hp[KAL_GAIN_L] += f64::abs(dry_kal - self.k_hp[KAL_OUT_L]) * kal_hp * 8.0;
            self.k_hp[KAL_GAIN_L] *= 0.5;
            if self.k_hp[KAL_GAIN_L] > kal_hp * 0.5 {
                self.k_hp[KAL_GAIN_L] = kal_hp * 0.5;
            }
            self.k_hp[KAL_OUT_L] += dry_kal * (1.0 - (0.68 + kal_hp * 0.157));
            self.k_hp[PREV_SAMP_L3] = self.k_hp[PREV_SAMP_L2];
            self.k_hp[PREV_SAMP_L2] = self.k_hp[PREV_SAMP_L1];
            self.k_hp[PREV_SAMP_L1] = self.k_hp[KAL_GAIN_L] * self.k_hp[KAL_OUT_L]
                + (1.0 - self.k_hp[KAL_GAIN_L]) * dry_kal;
            self.k_hp[PREV_SAMP_L1] = self.k_hp[PREV_SAMP_L1].clamp(-1.0, 1.0);
            input_sample_l = dry_sample_l + self.k_hp[KAL_OUT_L] * -0.777;
            dry_kal = {
                input_sample_l = input_sample_l * (1.0 - kal_lp) * 0.777;
                input_sample_l
            };
            input_sample_l *= 1.0 - kal_lp;
            self.k_lp[PREV_SLEW_L3] += self.k_lp[PREV_SAMP_L3] - self.k_lp[PREV_SAMP_L2];
            self.k_lp[PREV_SLEW_L3] *= 0.5;
            self.k_lp[PREV_SLEW_L2] += self.k_lp[PREV_SAMP_L2] - self.k_lp[PREV_SAMP_L1];
            self.k_lp[PREV_SLEW_L2] *= 0.5;
            self.k_lp[PREV_SLEW_L1] += self.k_lp[PREV_SAMP_L1] - input_sample_l;
            self.k_lp[PREV_SLEW_L1] *= 0.5;
            self.k_lp[ACC_SLEW_L2] += self.k_lp[PREV_SLEW_L3] - self.k_lp[PREV_SLEW_L2];
            self.k_lp[ACC_SLEW_L2] *= 0.5;
            self.k_lp[ACC_SLEW_L1] += self.k_lp[PREV_SLEW_L2] - self.k_lp[PREV_SLEW_L1];
            self.k_lp[ACC_SLEW_L1] *= 0.5;
            self.k_lp[ACC_SLEW_L3] += self.k_lp[ACC_SLEW_L2] - self.k_lp[ACC_SLEW_L1];
            self.k_lp[ACC_SLEW_L3] *= 0.5;
            self.k_lp[KAL_OUT_L] +=
                self.k_lp[PREV_SAMP_L1] + self.k_lp[PREV_SLEW_L2] + self.k_lp[ACC_SLEW_L3];
            self.k_lp[KAL_OUT_L] *= 0.5;
            self.k_lp[KAL_GAIN_L] += f64::abs(dry_kal - self.k_lp[KAL_OUT_L]) * kal_lp * 8.0;
            self.k_lp[KAL_GAIN_L] *= 0.5;
            if self.k_lp[KAL_GAIN_L] > kal_lp * 0.5 {
                self.k_lp[KAL_GAIN_L] = kal_lp * 0.5;
            }
            self.k_lp[KAL_OUT_L] += dry_kal * (1.0 - (0.68 + kal_lp * 0.157));
            self.k_lp[PREV_SAMP_L3] = self.k_lp[PREV_SAMP_L2];
            self.k_lp[PREV_SAMP_L2] = self.k_lp[PREV_SAMP_L1];
            self.k_lp[PREV_SAMP_L1] = self.k_lp[KAL_GAIN_L] * self.k_lp[KAL_OUT_L]
                + (1.0 - self.k_lp[KAL_GAIN_L]) * dry_kal;
            self.k_lp[PREV_SAMP_L1] = self.k_lp[PREV_SAMP_L1].clamp(-1.0, 1.0);
            input_sample_l = f64::sin(self.k_lp[KAL_OUT_L] * 0.7943) * 1.2589;
            dry_kal = {
                input_sample_r = input_sample_r * (1.0 - kal_hp) * 0.777;
                input_sample_r
            };
            input_sample_r *= 1.0 - kal_hp;
            self.k_hp[PREV_SLEW_R3] += self.k_hp[PREV_SAMP_R3] - self.k_hp[PREV_SAMP_R2];
            self.k_hp[PREV_SLEW_R3] *= 0.5;
            self.k_hp[PREV_SLEW_R2] += self.k_hp[PREV_SAMP_R2] - self.k_hp[PREV_SAMP_R1];
            self.k_hp[PREV_SLEW_R2] *= 0.5;
            self.k_hp[PREV_SLEW_R1] += self.k_hp[PREV_SAMP_R1] - input_sample_r;
            self.k_hp[PREV_SLEW_R1] *= 0.5;
            self.k_hp[ACC_SLEW_R2] += self.k_hp[PREV_SLEW_R3] - self.k_hp[PREV_SLEW_R2];
            self.k_hp[ACC_SLEW_R2] *= 0.5;
            self.k_hp[ACC_SLEW_R1] += self.k_hp[PREV_SLEW_R2] - self.k_hp[PREV_SLEW_R1];
            self.k_hp[ACC_SLEW_R1] *= 0.5;
            self.k_hp[ACC_SLEW_R3] += self.k_hp[ACC_SLEW_R2] - self.k_hp[ACC_SLEW_R1];
            self.k_hp[ACC_SLEW_R3] *= 0.5;
            self.k_hp[KAL_OUT_R] +=
                self.k_hp[PREV_SAMP_R1] + self.k_hp[PREV_SLEW_R2] + self.k_hp[ACC_SLEW_R3];
            self.k_hp[KAL_OUT_R] *= 0.5;
            self.k_hp[KAL_GAIN_R] += f64::abs(dry_kal - self.k_hp[KAL_OUT_R]) * kal_hp * 8.0;
            self.k_hp[KAL_GAIN_R] *= 0.5;
            if self.k_hp[KAL_GAIN_R] > kal_hp * 0.5 {
                self.k_hp[KAL_GAIN_R] = kal_hp * 0.5;
            }
            self.k_hp[KAL_OUT_R] += dry_kal * (1.0 - (0.68 + kal_hp * 0.157));
            self.k_hp[PREV_SAMP_R3] = self.k_hp[PREV_SAMP_R2];
            self.k_hp[PREV_SAMP_R2] = self.k_hp[PREV_SAMP_R1];
            self.k_hp[PREV_SAMP_R1] = self.k_hp[KAL_GAIN_R] * self.k_hp[KAL_OUT_R]
                + (1.0 - self.k_hp[KAL_GAIN_R]) * dry_kal;
            self.k_hp[PREV_SAMP_R1] = self.k_hp[PREV_SAMP_R1].clamp(-1.0, 1.0);
            input_sample_r = dry_sample_r + self.k_hp[KAL_OUT_R] * -0.777;
            dry_kal = {
                input_sample_r = input_sample_r * (1.0 - kal_lp) * 0.777;
                input_sample_r
            };
            input_sample_r *= 1.0 - kal_lp;
            self.k_lp[PREV_SLEW_R3] += self.k_lp[PREV_SAMP_R3] - self.k_lp[PREV_SAMP_R2];
            self.k_lp[PREV_SLEW_R3] *= 0.5;
            self.k_lp[PREV_SLEW_R2] += self.k_lp[PREV_SAMP_R2] - self.k_lp[PREV_SAMP_R1];
            self.k_lp[PREV_SLEW_R2] *= 0.5;
            self.k_lp[PREV_SLEW_R1] += self.k_lp[PREV_SAMP_R1] - input_sample_r;
            self.k_lp[PREV_SLEW_R1] *= 0.5;
            self.k_lp[ACC_SLEW_R2] += self.k_lp[PREV_SLEW_R3] - self.k_lp[PREV_SLEW_R2];
            self.k_lp[ACC_SLEW_R2] *= 0.5;
            self.k_lp[ACC_SLEW_R1] += self.k_lp[PREV_SLEW_R2] - self.k_lp[PREV_SLEW_R1];
            self.k_lp[ACC_SLEW_R1] *= 0.5;
            self.k_lp[ACC_SLEW_R3] += self.k_lp[ACC_SLEW_R2] - self.k_lp[ACC_SLEW_R1];
            self.k_lp[ACC_SLEW_R3] *= 0.5;
            self.k_lp[KAL_OUT_R] +=
                self.k_lp[PREV_SAMP_R1] + self.k_lp[PREV_SLEW_R2] + self.k_lp[ACC_SLEW_R3];
            self.k_lp[KAL_OUT_R] *= 0.5;
            self.k_lp[KAL_GAIN_R] += f64::abs(dry_kal - self.k_lp[KAL_OUT_R]) * kal_lp * 8.0;
            self.k_lp[KAL_GAIN_R] *= 0.5;
            if self.k_lp[KAL_GAIN_R] > kal_lp * 0.5 {
                self.k_lp[KAL_GAIN_R] = kal_lp * 0.5;
            }
            self.k_lp[KAL_OUT_R] += dry_kal * (1.0 - (0.68 + kal_lp * 0.157));
            self.k_lp[PREV_SAMP_R3] = self.k_lp[PREV_SAMP_R2];
            self.k_lp[PREV_SAMP_R2] = self.k_lp[PREV_SAMP_R1];
            self.k_lp[PREV_SAMP_R1] = self.k_lp[KAL_GAIN_R] * self.k_lp[KAL_OUT_R]
                + (1.0 - self.k_lp[KAL_GAIN_R]) * dry_kal;
            self.k_lp[PREV_SAMP_R1] = self.k_lp[PREV_SAMP_R1].clamp(-1.0, 1.0);
            input_sample_r = f64::sin(self.k_lp[KAL_OUT_R] * 0.7943) * 1.2589;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
