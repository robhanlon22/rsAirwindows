//! Kalman · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Kalman",
    "rsklmn",
    &[
        Parameter::new("Kalman", 0.5),
        Parameter::new("Inv/Wet", 1.0),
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
#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
    kal: [f64; 22],
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_kalman, control_inv_wet] = params;
        let kalman: f64 = 1.0 - f64::powf(f64::from(control_kalman), 2.0);
        let wet = f64::from(control_inv_wet) * 2.0 - 1.0;
        let mut dry: f64 = 2.0 - f64::from(control_inv_wet) * 2.0;
        if dry > 1.0 {
            dry = 1.0;
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            let mut dry_kal: f64 = {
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
            self.kal[KAL_GAIN_L] += f64::abs(dry_kal - self.kal[KAL_OUT_L]) * kalman * 8.0;
            self.kal[KAL_GAIN_L] *= 0.5;
            if self.kal[KAL_GAIN_L] > kalman * 0.5 {
                self.kal[KAL_GAIN_L] = kalman * 0.5;
            }
            self.kal[KAL_OUT_L] += dry_kal * (1.0 - (0.68 + kalman * 0.157));
            self.kal[PREV_SAMP_L3] = self.kal[PREV_SAMP_L2];
            self.kal[PREV_SAMP_L2] = self.kal[PREV_SAMP_L1];
            self.kal[PREV_SAMP_L1] =
                self.kal[KAL_GAIN_L] * self.kal[KAL_OUT_L] + (1.0 - self.kal[KAL_GAIN_L]) * dry_kal;
            self.kal[PREV_SAMP_L1] = self.kal[PREV_SAMP_L1].clamp(-1.0, 1.0);
            input_sample_l = dry_sample_l * dry + self.kal[KAL_OUT_L] * wet * 0.777;
            dry_kal = {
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
            self.kal[KAL_GAIN_R] += f64::abs(dry_kal - self.kal[KAL_OUT_R]) * kalman * 8.0;
            self.kal[KAL_GAIN_R] *= 0.5;
            if self.kal[KAL_GAIN_R] > kalman * 0.5 {
                self.kal[KAL_GAIN_R] = kalman * 0.5;
            }
            self.kal[KAL_OUT_R] += dry_kal * (1.0 - (0.68 + kalman * 0.157));
            self.kal[PREV_SAMP_R3] = self.kal[PREV_SAMP_R2];
            self.kal[PREV_SAMP_R2] = self.kal[PREV_SAMP_R1];
            self.kal[PREV_SAMP_R1] =
                self.kal[KAL_GAIN_R] * self.kal[KAL_OUT_R] + (1.0 - self.kal[KAL_GAIN_R]) * dry_kal;
            self.kal[PREV_SAMP_R1] = self.kal[PREV_SAMP_R1].clamp(-1.0, 1.0);
            input_sample_r = dry_sample_r * dry + self.kal[KAL_OUT_R] * wet * 0.777;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
