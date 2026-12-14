//! BiquadHiLo · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BiquadHiLo",
    "rsbiqh",
    &[
        Parameter::new("Highpas", 0.0),
        Parameter::new("Lowpass", 0.0),
    ],
);

const HILP_FREQ: usize = 0;
const HILP_TEMP: usize = 1;
const HILP_A0: usize = 2;
const HILP_A1: usize = 3;
const HILP_B1: usize = 4;
const HILP_B2: usize = 5;
const HILP_C0: usize = 6;
const HILP_C1: usize = 7;
const HILP_D1: usize = 8;
const HILP_D2: usize = 9;
const HILP_E0: usize = 10;
const HILP_E1: usize = 11;
const HILP_F1: usize = 12;
const HILP_F2: usize = 13;
const HILP_A_L1: usize = 14;
const HILP_A_L2: usize = 15;
const HILP_A_R1: usize = 16;
const HILP_A_R2: usize = 17;
const HILP_C_L1: usize = 18;
const HILP_C_L2: usize = 19;
const HILP_C_R1: usize = 20;
const HILP_C_R2: usize = 21;
const HILP_E_L1: usize = 22;
const HILP_E_L2: usize = 23;
const HILP_E_R1: usize = 24;
const HILP_E_R2: usize = 25;
#[derive(Debug, Default)]
struct State {
    highpass: [f64; 26],
    lowpass: [f64; 26],
    noise: crate::noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_highpas, control_lowpass] = params;
        self.highpass[HILP_FREQ] = (f64::from(control_highpas) * 330.0 + 20.0) / sample_rate;
        let mut highpass_engage: bool = true;
        if f64::from(control_highpas) == 0.0 {
            highpass_engage = false;
        }
        self.lowpass[HILP_FREQ] =
            (f64::powf(1.0 - f64::from(control_lowpass), 2.0) * 17000.0 + 3000.0) / sample_rate;
        let mut lowpass_engage: bool = true;
        if f64::from(control_lowpass) == 0.0 {
            lowpass_engage = false;
        }
        let mut k = f64::tan(std::f64::consts::PI * self.highpass[HILP_FREQ]);
        let mut norm: f64 = 1.0 / (1.0 + k / 1.93185165 + k * k);
        self.highpass[HILP_A0] = norm;
        self.highpass[HILP_A1] = -2.0 * self.highpass[HILP_A0];
        self.highpass[HILP_B1] = 2.0 * (k * k - 1.0) * norm;
        self.highpass[HILP_B2] = (1.0 - k / 1.93185165 + k * k) * norm;
        norm = 1.0 / (1.0 + k / 0.70710678 + k * k);
        self.highpass[HILP_C0] = norm;
        self.highpass[HILP_C1] = -2.0 * self.highpass[HILP_C0];
        self.highpass[HILP_D1] = 2.0 * (k * k - 1.0) * norm;
        self.highpass[HILP_D2] = (1.0 - k / 0.70710678 + k * k) * norm;
        norm = 1.0 / (1.0 + k / 0.51763809 + k * k);
        self.highpass[HILP_E0] = norm;
        self.highpass[HILP_E1] = -2.0 * self.highpass[HILP_E0];
        self.highpass[HILP_F1] = 2.0 * (k * k - 1.0) * norm;
        self.highpass[HILP_F2] = (1.0 - k / 0.51763809 + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.lowpass[HILP_FREQ]);
        norm = 1.0 / (1.0 + k / 1.93185165 + k * k);
        self.lowpass[HILP_A0] = k * k * norm;
        self.lowpass[HILP_A1] = 2.0 * self.lowpass[HILP_A0];
        self.lowpass[HILP_B1] = 2.0 * (k * k - 1.0) * norm;
        self.lowpass[HILP_B2] = (1.0 - k / 1.93185165 + k * k) * norm;
        norm = 1.0 / (1.0 + k / 0.70710678 + k * k);
        self.lowpass[HILP_C0] = k * k * norm;
        self.lowpass[HILP_C1] = 2.0 * self.lowpass[HILP_C0];
        self.lowpass[HILP_D1] = 2.0 * (k * k - 1.0) * norm;
        self.lowpass[HILP_D2] = (1.0 - k / 0.70710678 + k * k) * norm;
        norm = 1.0 / (1.0 + k / 0.51763809 + k * k);
        self.lowpass[HILP_E0] = k * k * norm;
        self.lowpass[HILP_E1] = 2.0 * self.lowpass[HILP_E0];
        self.lowpass[HILP_F1] = 2.0 * (k * k - 1.0) * norm;
        self.lowpass[HILP_F2] = (1.0 - k / 0.51763809 + k * k) * norm;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            if highpass_engage {
                self.highpass[HILP_TEMP] =
                    input_sample_l * self.highpass[HILP_A0] + self.highpass[HILP_A_L1];
                self.highpass[HILP_A_L1] = input_sample_l * self.highpass[HILP_A1]
                    - self.highpass[HILP_TEMP] * self.highpass[HILP_B1]
                    + self.highpass[HILP_A_L2];
                self.highpass[HILP_A_L2] = input_sample_l * self.highpass[HILP_A0]
                    - self.highpass[HILP_TEMP] * self.highpass[HILP_B2];
                input_sample_l = self.highpass[HILP_TEMP];
                self.highpass[HILP_TEMP] =
                    input_sample_l * self.highpass[HILP_C0] + self.highpass[HILP_C_L1];
                self.highpass[HILP_C_L1] = input_sample_l * self.highpass[HILP_C1]
                    - self.highpass[HILP_TEMP] * self.highpass[HILP_D1]
                    + self.highpass[HILP_C_L2];
                self.highpass[HILP_C_L2] = input_sample_l * self.highpass[HILP_C0]
                    - self.highpass[HILP_TEMP] * self.highpass[HILP_D2];
                input_sample_l = self.highpass[HILP_TEMP];
                self.highpass[HILP_TEMP] =
                    input_sample_l * self.highpass[HILP_E0] + self.highpass[HILP_E_L1];
                self.highpass[HILP_E_L1] = input_sample_l * self.highpass[HILP_E1]
                    - self.highpass[HILP_TEMP] * self.highpass[HILP_F1]
                    + self.highpass[HILP_E_L2];
                self.highpass[HILP_E_L2] = input_sample_l * self.highpass[HILP_E0]
                    - self.highpass[HILP_TEMP] * self.highpass[HILP_F2];
                input_sample_l = self.highpass[HILP_TEMP];
                self.highpass[HILP_TEMP] =
                    input_sample_r * self.highpass[HILP_A0] + self.highpass[HILP_A_R1];
                self.highpass[HILP_A_R1] = input_sample_r * self.highpass[HILP_A1]
                    - self.highpass[HILP_TEMP] * self.highpass[HILP_B1]
                    + self.highpass[HILP_A_R2];
                self.highpass[HILP_A_R2] = input_sample_r * self.highpass[HILP_A0]
                    - self.highpass[HILP_TEMP] * self.highpass[HILP_B2];
                input_sample_r = self.highpass[HILP_TEMP];
                self.highpass[HILP_TEMP] =
                    input_sample_r * self.highpass[HILP_C0] + self.highpass[HILP_C_R1];
                self.highpass[HILP_C_R1] = input_sample_r * self.highpass[HILP_C1]
                    - self.highpass[HILP_TEMP] * self.highpass[HILP_D1]
                    + self.highpass[HILP_C_R2];
                self.highpass[HILP_C_R2] = input_sample_r * self.highpass[HILP_C0]
                    - self.highpass[HILP_TEMP] * self.highpass[HILP_D2];
                input_sample_r = self.highpass[HILP_TEMP];
                self.highpass[HILP_TEMP] =
                    input_sample_r * self.highpass[HILP_E0] + self.highpass[HILP_E_R1];
                self.highpass[HILP_E_R1] = input_sample_r * self.highpass[HILP_E1]
                    - self.highpass[HILP_TEMP] * self.highpass[HILP_F1]
                    + self.highpass[HILP_E_R2];
                self.highpass[HILP_E_R2] = input_sample_r * self.highpass[HILP_E0]
                    - self.highpass[HILP_TEMP] * self.highpass[HILP_F2];
                input_sample_r = self.highpass[HILP_TEMP];
            } else {
                self.highpass[HILP_A_L1] = {
                    self.highpass[HILP_A_L2] = {
                        self.highpass[HILP_A_R1] = {
                            self.highpass[HILP_A_R2] = 0.0;
                            self.highpass[HILP_A_R2]
                        };
                        self.highpass[HILP_A_R1]
                    };
                    self.highpass[HILP_A_L2]
                };
            }
            if lowpass_engage {
                self.lowpass[HILP_TEMP] =
                    input_sample_l * self.lowpass[HILP_A0] + self.lowpass[HILP_A_L1];
                self.lowpass[HILP_A_L1] = input_sample_l * self.lowpass[HILP_A1]
                    - self.lowpass[HILP_TEMP] * self.lowpass[HILP_B1]
                    + self.lowpass[HILP_A_L2];
                self.lowpass[HILP_A_L2] = input_sample_l * self.lowpass[HILP_A0]
                    - self.lowpass[HILP_TEMP] * self.lowpass[HILP_B2];
                input_sample_l = self.lowpass[HILP_TEMP];
                self.lowpass[HILP_TEMP] =
                    input_sample_l * self.lowpass[HILP_C0] + self.lowpass[HILP_C_L1];
                self.lowpass[HILP_C_L1] = input_sample_l * self.lowpass[HILP_C1]
                    - self.lowpass[HILP_TEMP] * self.lowpass[HILP_D1]
                    + self.lowpass[HILP_C_L2];
                self.lowpass[HILP_C_L2] = input_sample_l * self.lowpass[HILP_C0]
                    - self.lowpass[HILP_TEMP] * self.lowpass[HILP_D2];
                input_sample_l = self.lowpass[HILP_TEMP];
                self.lowpass[HILP_TEMP] =
                    input_sample_l * self.lowpass[HILP_E0] + self.lowpass[HILP_E_L1];
                self.lowpass[HILP_E_L1] = input_sample_l * self.lowpass[HILP_E1]
                    - self.lowpass[HILP_TEMP] * self.lowpass[HILP_F1]
                    + self.lowpass[HILP_E_L2];
                self.lowpass[HILP_E_L2] = input_sample_l * self.lowpass[HILP_E0]
                    - self.lowpass[HILP_TEMP] * self.lowpass[HILP_F2];
                input_sample_l = self.lowpass[HILP_TEMP];
                self.lowpass[HILP_TEMP] =
                    input_sample_r * self.lowpass[HILP_A0] + self.lowpass[HILP_A_R1];
                self.lowpass[HILP_A_R1] = input_sample_r * self.lowpass[HILP_A1]
                    - self.lowpass[HILP_TEMP] * self.lowpass[HILP_B1]
                    + self.lowpass[HILP_A_R2];
                self.lowpass[HILP_A_R2] = input_sample_r * self.lowpass[HILP_A0]
                    - self.lowpass[HILP_TEMP] * self.lowpass[HILP_B2];
                input_sample_r = self.lowpass[HILP_TEMP];
                self.lowpass[HILP_TEMP] =
                    input_sample_r * self.lowpass[HILP_C0] + self.lowpass[HILP_C_R1];
                self.lowpass[HILP_C_R1] = input_sample_r * self.lowpass[HILP_C1]
                    - self.lowpass[HILP_TEMP] * self.lowpass[HILP_D1]
                    + self.lowpass[HILP_C_R2];
                self.lowpass[HILP_C_R2] = input_sample_r * self.lowpass[HILP_C0]
                    - self.lowpass[HILP_TEMP] * self.lowpass[HILP_D2];
                input_sample_r = self.lowpass[HILP_TEMP];
                self.lowpass[HILP_TEMP] =
                    input_sample_r * self.lowpass[HILP_E0] + self.lowpass[HILP_E_R1];
                self.lowpass[HILP_E_R1] = input_sample_r * self.lowpass[HILP_E1]
                    - self.lowpass[HILP_TEMP] * self.lowpass[HILP_F1]
                    + self.lowpass[HILP_E_R2];
                self.lowpass[HILP_E_R2] = input_sample_r * self.lowpass[HILP_E0]
                    - self.lowpass[HILP_TEMP] * self.lowpass[HILP_F2];
                input_sample_r = self.lowpass[HILP_TEMP];
            } else {
                self.lowpass[HILP_A_L1] = {
                    self.lowpass[HILP_A_L2] = {
                        self.lowpass[HILP_A_R1] = {
                            self.lowpass[HILP_A_R2] = 0.0;
                            self.lowpass[HILP_A_R2]
                        };
                        self.lowpass[HILP_A_R1]
                    };
                    self.lowpass[HILP_A_L2]
                };
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
