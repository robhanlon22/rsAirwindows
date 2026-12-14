//! BiquadStack · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BiquadStack",
    "rsbiqk",
    &[
        Parameter::new("Freq", 0.5),
        Parameter::new("Level", 0.5),
        Parameter::new("Reso", 0.5),
    ],
);

const BIQS_FREQ: usize = 0;
const BIQS_RESO: usize = 1;
const BIQS_LEVEL: usize = 2;
const BIQS_LEVEL_A: usize = 3;
const BIQS_LEVEL_B: usize = 4;
const BIQS_NONLIN: usize = 5;
const BIQS_TEMP: usize = 6;
const BIQS_DIS: usize = 7;
const BIQS_A0: usize = 8;
const BIQS_A_A0: usize = 9;
const BIQS_A_B0: usize = 10;
const BIQS_B1: usize = 11;
const BIQS_B_A1: usize = 12;
const BIQS_B_B1: usize = 13;
const BIQS_B2: usize = 14;
const BIQS_B_A2: usize = 15;
const BIQS_B_B2: usize = 16;
const BIQS_C0: usize = 17;
const BIQS_C_A0: usize = 18;
const BIQS_C_B0: usize = 19;
const BIQS_D1: usize = 20;
const BIQS_D_A1: usize = 21;
const BIQS_D_B1: usize = 22;
const BIQS_D2: usize = 23;
const BIQS_D_A2: usize = 24;
const BIQS_D_B2: usize = 25;
const BIQS_E0: usize = 26;
const BIQS_E_A0: usize = 27;
const BIQS_E_B0: usize = 28;
const BIQS_F1: usize = 29;
const BIQS_F_A1: usize = 30;
const BIQS_F_B1: usize = 31;
const BIQS_F2: usize = 32;
const BIQS_F_A2: usize = 33;
const BIQS_F_B2: usize = 34;
const BIQS_A_L1: usize = 35;
const BIQS_A_L2: usize = 36;
const BIQS_A_R1: usize = 37;
const BIQS_A_R2: usize = 38;
const BIQS_C_L1: usize = 39;
const BIQS_C_L2: usize = 40;
const BIQS_C_R1: usize = 41;
const BIQS_C_R2: usize = 42;
const BIQS_E_L1: usize = 43;
const BIQS_E_L2: usize = 44;
const BIQS_E_R1: usize = 45;
const BIQS_E_R2: usize = 46;
const BIQS_OUT_L: usize = 47;
const BIQS_OUT_R: usize = 48;
#[derive(Debug)]
struct State {
    biqs: [f64; 49],
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            biqs: [0.0; 49],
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
        let &[control_freq, control_level, control_reso] = params;
        let mut sample_frames = left.len() as i32;
        let in_frames_to_process: i32 = sample_frames;
        self.biqs[BIQS_LEVEL_A] = self.biqs[BIQS_LEVEL_B];
        self.biqs[BIQS_A_A0] = self.biqs[BIQS_A_B0];
        self.biqs[BIQS_B_A1] = self.biqs[BIQS_B_B1];
        self.biqs[BIQS_B_A2] = self.biqs[BIQS_B_B2];
        self.biqs[BIQS_C_A0] = self.biqs[BIQS_C_B0];
        self.biqs[BIQS_D_A1] = self.biqs[BIQS_D_B1];
        self.biqs[BIQS_D_A2] = self.biqs[BIQS_D_B2];
        self.biqs[BIQS_E_A0] = self.biqs[BIQS_E_B0];
        self.biqs[BIQS_F_A1] = self.biqs[BIQS_F_B1];
        self.biqs[BIQS_F_A2] = self.biqs[BIQS_F_B2];
        self.biqs[BIQS_FREQ] =
            (f64::powf(f64::from(control_freq), 4.0) * 19980.0 + 20.0) / sample_rate;
        self.biqs[BIQS_NONLIN] = f64::from(control_level);
        self.biqs[BIQS_LEVEL_B] = self.biqs[BIQS_NONLIN] * 2.0 - 1.0;
        if self.biqs[BIQS_LEVEL_B] > 0.0 {
            self.biqs[BIQS_LEVEL_B] *= 2.0;
        }
        self.biqs[BIQS_RESO] = 0.5 + self.biqs[BIQS_NONLIN] * 0.5 + f64::sqrt(self.biqs[BIQS_FREQ])
            - (1.0 - f64::powf(1.0 - f64::from(control_reso), 2.0))
            + 0.5
            + self.biqs[BIQS_NONLIN] * 0.5;
        let k = f64::tan(std::f64::consts::PI * self.biqs[BIQS_FREQ]);
        let mut norm: f64 = 1.0 / (1.0 + k / (self.biqs[BIQS_RESO] * 1.93185165) + k * k);
        self.biqs[BIQS_A_B0] = k / (self.biqs[BIQS_RESO] * 1.93185165) * norm;
        self.biqs[BIQS_B_B1] = 2.0 * (k * k - 1.0) * norm;
        self.biqs[BIQS_B_B2] = (1.0 - k / (self.biqs[BIQS_RESO] * 1.93185165) + k * k) * norm;
        norm = 1.0 / (1.0 + k / (self.biqs[BIQS_RESO] * 0.70710678) + k * k);
        self.biqs[BIQS_C_B0] = k / (self.biqs[BIQS_RESO] * 0.70710678) * norm;
        self.biqs[BIQS_D_B1] = 2.0 * (k * k - 1.0) * norm;
        self.biqs[BIQS_D_B2] = (1.0 - k / (self.biqs[BIQS_RESO] * 0.70710678) + k * k) * norm;
        norm = 1.0 / (1.0 + k / (self.biqs[BIQS_RESO] * 0.51763809) + k * k);
        self.biqs[BIQS_E_B0] = k / (self.biqs[BIQS_RESO] * 0.51763809) * norm;
        self.biqs[BIQS_F_B1] = 2.0 * (k * k - 1.0) * norm;
        self.biqs[BIQS_F_B2] = (1.0 - k / (self.biqs[BIQS_RESO] * 0.51763809) + k * k) * norm;
        if self.biqs[BIQS_A_A0] == 0.0 {
            self.biqs[BIQS_LEVEL_A] = self.biqs[BIQS_LEVEL_B];
            self.biqs[BIQS_A_A0] = self.biqs[BIQS_A_B0];
            self.biqs[BIQS_B_A1] = self.biqs[BIQS_B_B1];
            self.biqs[BIQS_B_A2] = self.biqs[BIQS_B_B2];
            self.biqs[BIQS_C_A0] = self.biqs[BIQS_C_B0];
            self.biqs[BIQS_D_A1] = self.biqs[BIQS_D_B1];
            self.biqs[BIQS_D_A2] = self.biqs[BIQS_D_B2];
            self.biqs[BIQS_E_A0] = self.biqs[BIQS_E_B0];
            self.biqs[BIQS_F_A1] = self.biqs[BIQS_F_B1];
            self.biqs[BIQS_F_A2] = self.biqs[BIQS_F_B2];
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            sample_frames -= 1;
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let buf: f64 = f64::from(sample_frames) / f64::from(in_frames_to_process);
            self.biqs[BIQS_LEVEL] =
                self.biqs[BIQS_LEVEL_A] * buf + self.biqs[BIQS_LEVEL_B] * (1.0 - buf);
            self.biqs[BIQS_A0] = self.biqs[BIQS_A_A0] * buf + self.biqs[BIQS_A_B0] * (1.0 - buf);
            self.biqs[BIQS_B1] = self.biqs[BIQS_B_A1] * buf + self.biqs[BIQS_B_B1] * (1.0 - buf);
            self.biqs[BIQS_B2] = self.biqs[BIQS_B_A2] * buf + self.biqs[BIQS_B_B2] * (1.0 - buf);
            self.biqs[BIQS_C0] = self.biqs[BIQS_C_A0] * buf + self.biqs[BIQS_C_B0] * (1.0 - buf);
            self.biqs[BIQS_D1] = self.biqs[BIQS_D_A1] * buf + self.biqs[BIQS_D_B1] * (1.0 - buf);
            self.biqs[BIQS_D2] = self.biqs[BIQS_D_A2] * buf + self.biqs[BIQS_D_B2] * (1.0 - buf);
            self.biqs[BIQS_E0] = self.biqs[BIQS_E_A0] * buf + self.biqs[BIQS_E_B0] * (1.0 - buf);
            self.biqs[BIQS_F1] = self.biqs[BIQS_F_A1] * buf + self.biqs[BIQS_F_B1] * (1.0 - buf);
            self.biqs[BIQS_F2] = self.biqs[BIQS_F_A2] * buf + self.biqs[BIQS_F_B2] * (1.0 - buf);
            self.biqs[BIQS_OUT_L] = input_sample_l * f64::abs(self.biqs[BIQS_LEVEL]);
            self.biqs[BIQS_DIS] = f64::abs(
                self.biqs[BIQS_A0] * (1.0 + self.biqs[BIQS_OUT_L] * self.biqs[BIQS_NONLIN]),
            );
            if self.biqs[BIQS_DIS] > 1.0 {
                self.biqs[BIQS_DIS] = 1.0;
            }
            self.biqs[BIQS_TEMP] =
                self.biqs[BIQS_OUT_L] * self.biqs[BIQS_DIS] + self.biqs[BIQS_A_L1];
            self.biqs[BIQS_A_L1] = self.biqs[BIQS_A_L2] - self.biqs[BIQS_TEMP] * self.biqs[BIQS_B1];
            self.biqs[BIQS_A_L2] = self.biqs[BIQS_OUT_L] * -self.biqs[BIQS_DIS]
                - self.biqs[BIQS_TEMP] * self.biqs[BIQS_B2];
            crate::biquad::bound_history::<16>(&mut self.biqs, BIQS_A_L1);
            self.biqs[BIQS_OUT_L] = self.biqs[BIQS_TEMP];
            self.biqs[BIQS_DIS] = f64::abs(
                self.biqs[BIQS_C0] * (1.0 + self.biqs[BIQS_OUT_L] * self.biqs[BIQS_NONLIN]),
            );
            if self.biqs[BIQS_DIS] > 1.0 {
                self.biqs[BIQS_DIS] = 1.0;
            }
            self.biqs[BIQS_TEMP] =
                self.biqs[BIQS_OUT_L] * self.biqs[BIQS_DIS] + self.biqs[BIQS_C_L1];
            self.biqs[BIQS_C_L1] = self.biqs[BIQS_C_L2] - self.biqs[BIQS_TEMP] * self.biqs[BIQS_D1];
            self.biqs[BIQS_C_L2] = self.biqs[BIQS_OUT_L] * -self.biqs[BIQS_DIS]
                - self.biqs[BIQS_TEMP] * self.biqs[BIQS_D2];
            crate::biquad::bound_history::<16>(&mut self.biqs, BIQS_C_L1);
            self.biqs[BIQS_OUT_L] = self.biqs[BIQS_TEMP];
            self.biqs[BIQS_DIS] = f64::abs(
                self.biqs[BIQS_E0] * (1.0 + self.biqs[BIQS_OUT_L] * self.biqs[BIQS_NONLIN]),
            );
            if self.biqs[BIQS_DIS] > 1.0 {
                self.biqs[BIQS_DIS] = 1.0;
            }
            self.biqs[BIQS_TEMP] =
                self.biqs[BIQS_OUT_L] * self.biqs[BIQS_DIS] + self.biqs[BIQS_E_L1];
            self.biqs[BIQS_E_L1] = self.biqs[BIQS_E_L2] - self.biqs[BIQS_TEMP] * self.biqs[BIQS_F1];
            self.biqs[BIQS_E_L2] = self.biqs[BIQS_OUT_L] * -self.biqs[BIQS_DIS]
                - self.biqs[BIQS_TEMP] * self.biqs[BIQS_F2];
            crate::biquad::bound_history::<16>(&mut self.biqs, BIQS_E_L1);
            self.biqs[BIQS_OUT_L] = self.biqs[BIQS_TEMP];
            self.biqs[BIQS_OUT_L] *= self.biqs[BIQS_LEVEL];
            if self.biqs[BIQS_LEVEL] > 1.0 {
                self.biqs[BIQS_OUT_L] *= self.biqs[BIQS_LEVEL];
            }
            self.biqs[BIQS_OUT_R] = input_sample_r * f64::abs(self.biqs[BIQS_LEVEL]);
            self.biqs[BIQS_DIS] = f64::abs(
                self.biqs[BIQS_A0] * (1.0 + self.biqs[BIQS_OUT_R] * self.biqs[BIQS_NONLIN]),
            );
            if self.biqs[BIQS_DIS] > 1.0 {
                self.biqs[BIQS_DIS] = 1.0;
            }
            self.biqs[BIQS_TEMP] =
                self.biqs[BIQS_OUT_R] * self.biqs[BIQS_DIS] + self.biqs[BIQS_A_R1];
            self.biqs[BIQS_A_R1] = self.biqs[BIQS_A_R2] - self.biqs[BIQS_TEMP] * self.biqs[BIQS_B1];
            self.biqs[BIQS_A_R2] = self.biqs[BIQS_OUT_R] * -self.biqs[BIQS_DIS]
                - self.biqs[BIQS_TEMP] * self.biqs[BIQS_B2];
            crate::biquad::bound_history::<16>(&mut self.biqs, BIQS_A_R1);
            self.biqs[BIQS_OUT_R] = self.biqs[BIQS_TEMP];
            self.biqs[BIQS_DIS] = f64::abs(
                self.biqs[BIQS_C0] * (1.0 + self.biqs[BIQS_OUT_R] * self.biqs[BIQS_NONLIN]),
            );
            if self.biqs[BIQS_DIS] > 1.0 {
                self.biqs[BIQS_DIS] = 1.0;
            }
            self.biqs[BIQS_TEMP] =
                self.biqs[BIQS_OUT_R] * self.biqs[BIQS_DIS] + self.biqs[BIQS_C_R1];
            self.biqs[BIQS_C_R1] = self.biqs[BIQS_C_R2] - self.biqs[BIQS_TEMP] * self.biqs[BIQS_D1];
            self.biqs[BIQS_C_R2] = self.biqs[BIQS_OUT_R] * -self.biqs[BIQS_DIS]
                - self.biqs[BIQS_TEMP] * self.biqs[BIQS_D2];
            crate::biquad::bound_history::<16>(&mut self.biqs, BIQS_C_R1);
            self.biqs[BIQS_OUT_R] = self.biqs[BIQS_TEMP];
            self.biqs[BIQS_DIS] = f64::abs(
                self.biqs[BIQS_E0] * (1.0 + self.biqs[BIQS_OUT_R] * self.biqs[BIQS_NONLIN]),
            );
            if self.biqs[BIQS_DIS] > 1.0 {
                self.biqs[BIQS_DIS] = 1.0;
            }
            self.biqs[BIQS_TEMP] =
                self.biqs[BIQS_OUT_R] * self.biqs[BIQS_DIS] + self.biqs[BIQS_E_R1];
            self.biqs[BIQS_E_R1] = self.biqs[BIQS_E_R2] - self.biqs[BIQS_TEMP] * self.biqs[BIQS_F1];
            self.biqs[BIQS_E_R2] = self.biqs[BIQS_OUT_R] * -self.biqs[BIQS_DIS]
                - self.biqs[BIQS_TEMP] * self.biqs[BIQS_F2];
            crate::biquad::bound_history::<16>(&mut self.biqs, BIQS_E_R1);
            self.biqs[BIQS_OUT_R] = self.biqs[BIQS_TEMP];
            self.biqs[BIQS_OUT_R] *= self.biqs[BIQS_LEVEL];
            if self.biqs[BIQS_LEVEL] > 1.0 {
                self.biqs[BIQS_OUT_R] *= self.biqs[BIQS_LEVEL];
            }
            input_sample_l += self.biqs[BIQS_OUT_L];
            input_sample_r += self.biqs[BIQS_OUT_R];
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
