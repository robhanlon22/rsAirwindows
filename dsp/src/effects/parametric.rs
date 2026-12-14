//! Parametric · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Parametric",
    "rspara",
    &[
        Parameter::new("Tr Freq", 0.5),
        Parameter::new("Treble", 0.5),
        Parameter::new("Tr Reso", 0.5),
        Parameter::new("HM Freq", 0.5),
        Parameter::new("HighMid", 0.5),
        Parameter::new("HM Reso", 0.5),
        Parameter::new("LM Freq", 0.5),
        Parameter::new("LowMid", 0.5),
        Parameter::new("LM Reso", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

const BIQS_FREQ: usize = 0;
const BIQS_RESO: usize = 1;
const BIQS_LEVEL: usize = 2;
const BIQS_NONLIN: usize = 3;
const BIQS_TEMP: usize = 4;
const BIQS_DIS: usize = 5;
const BIQS_A0: usize = 6;
const BIQS_B1: usize = 8;
const BIQS_B2: usize = 9;
const BIQS_C0: usize = 10;
const BIQS_D1: usize = 12;
const BIQS_D2: usize = 13;
const BIQS_E0: usize = 14;
const BIQS_F1: usize = 16;
const BIQS_F2: usize = 17;
const BIQS_A_L1: usize = 18;
const BIQS_A_L2: usize = 19;
const BIQS_A_R1: usize = 20;
const BIQS_A_R2: usize = 21;
const BIQS_C_L1: usize = 22;
const BIQS_C_L2: usize = 23;
const BIQS_C_R1: usize = 24;
const BIQS_C_R2: usize = 25;
const BIQS_E_L1: usize = 26;
const BIQS_E_L2: usize = 27;
const BIQS_E_R1: usize = 28;
const BIQS_E_R2: usize = 29;
const BIQS_OUT_L: usize = 30;
const BIQS_OUT_R: usize = 31;
#[derive(Debug, Default)]
struct State {
    high: [f64; 32],
    hmid: [f64; 32],
    lmid: [f64; 32],
    noise: crate::noise::Stereo,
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
        let &[control_tr_freq, control_treble, control_tr_reso, control_hm_freq, control_high_mid, control_hm_reso, control_lm_freq, control_low_mid, control_lm_reso, control_dry_wet] =
            params;
        self.high[BIQS_FREQ] =
            (f64::powf(f64::from(control_tr_freq), 3.0) * 14500.0 + 1500.0) / sample_rate;
        if self.high[BIQS_FREQ] < 0.0001 {
            self.high[BIQS_FREQ] = 0.0001;
        }
        self.high[BIQS_NONLIN] = f64::from(control_treble);
        self.high[BIQS_LEVEL] = self.high[BIQS_NONLIN] * 2.0 - 1.0;
        if self.high[BIQS_LEVEL] > 0.0 {
            self.high[BIQS_LEVEL] *= 2.0;
        }
        self.high[BIQS_RESO] = 0.5 + self.high[BIQS_NONLIN] * 0.5 + f64::sqrt(self.high[BIQS_FREQ])
            - (1.0 - f64::powf(1.0 - f64::from(control_tr_reso), 2.0))
            + 0.5
            + self.high[BIQS_NONLIN] * 0.5;
        let mut k = f64::tan(std::f64::consts::PI * self.high[BIQS_FREQ]);
        let mut norm: f64 = 1.0 / (1.0 + k / (self.high[BIQS_RESO] * 1.93185165) + k * k);
        self.high[BIQS_A0] = k / (self.high[BIQS_RESO] * 1.93185165) * norm;
        self.high[BIQS_B1] = 2.0 * (k * k - 1.0) * norm;
        self.high[BIQS_B2] = (1.0 - k / (self.high[BIQS_RESO] * 1.93185165) + k * k) * norm;
        norm = 1.0 / (1.0 + k / (self.high[BIQS_RESO] * 0.70710678) + k * k);
        self.high[BIQS_C0] = k / (self.high[BIQS_RESO] * 0.70710678) * norm;
        self.high[BIQS_D1] = 2.0 * (k * k - 1.0) * norm;
        self.high[BIQS_D2] = (1.0 - k / (self.high[BIQS_RESO] * 0.70710678) + k * k) * norm;
        norm = 1.0 / (1.0 + k / (self.high[BIQS_RESO] * 0.51763809) + k * k);
        self.high[BIQS_E0] = k / (self.high[BIQS_RESO] * 0.51763809) * norm;
        self.high[BIQS_F1] = 2.0 * (k * k - 1.0) * norm;
        self.high[BIQS_F2] = (1.0 - k / (self.high[BIQS_RESO] * 0.51763809) + k * k) * norm;
        self.hmid[BIQS_FREQ] =
            (f64::powf(f64::from(control_hm_freq), 3.0) * 6400.0 + 600.0) / sample_rate;
        if self.hmid[BIQS_FREQ] < 0.0001 {
            self.hmid[BIQS_FREQ] = 0.0001;
        }
        self.hmid[BIQS_NONLIN] = f64::from(control_high_mid);
        self.hmid[BIQS_LEVEL] = self.hmid[BIQS_NONLIN] * 2.0 - 1.0;
        if self.hmid[BIQS_LEVEL] > 0.0 {
            self.hmid[BIQS_LEVEL] *= 2.0;
        }
        self.hmid[BIQS_RESO] = 0.5 + self.hmid[BIQS_NONLIN] * 0.5 + f64::sqrt(self.hmid[BIQS_FREQ])
            - (1.0 - f64::powf(1.0 - f64::from(control_hm_reso), 2.0))
            + 0.5
            + self.hmid[BIQS_NONLIN] * 0.5;
        k = f64::tan(std::f64::consts::PI * self.hmid[BIQS_FREQ]);
        norm = 1.0 / (1.0 + k / (self.hmid[BIQS_RESO] * 1.93185165) + k * k);
        self.hmid[BIQS_A0] = k / (self.hmid[BIQS_RESO] * 1.93185165) * norm;
        self.hmid[BIQS_B1] = 2.0 * (k * k - 1.0) * norm;
        self.hmid[BIQS_B2] = (1.0 - k / (self.hmid[BIQS_RESO] * 1.93185165) + k * k) * norm;
        norm = 1.0 / (1.0 + k / (self.hmid[BIQS_RESO] * 0.70710678) + k * k);
        self.hmid[BIQS_C0] = k / (self.hmid[BIQS_RESO] * 0.70710678) * norm;
        self.hmid[BIQS_D1] = 2.0 * (k * k - 1.0) * norm;
        self.hmid[BIQS_D2] = (1.0 - k / (self.hmid[BIQS_RESO] * 0.70710678) + k * k) * norm;
        norm = 1.0 / (1.0 + k / (self.hmid[BIQS_RESO] * 0.51763809) + k * k);
        self.hmid[BIQS_E0] = k / (self.hmid[BIQS_RESO] * 0.51763809) * norm;
        self.hmid[BIQS_F1] = 2.0 * (k * k - 1.0) * norm;
        self.hmid[BIQS_F2] = (1.0 - k / (self.hmid[BIQS_RESO] * 0.51763809) + k * k) * norm;
        self.lmid[BIQS_FREQ] =
            (f64::powf(f64::from(control_lm_freq), 3.0) * 2200.0 + 20.0) / sample_rate;
        if self.lmid[BIQS_FREQ] < 1e-05 {
            self.lmid[BIQS_FREQ] = 1e-05;
        }
        self.lmid[BIQS_NONLIN] = f64::from(control_low_mid);
        self.lmid[BIQS_LEVEL] = self.lmid[BIQS_NONLIN] * 2.0 - 1.0;
        if self.lmid[BIQS_LEVEL] > 0.0 {
            self.lmid[BIQS_LEVEL] *= 2.0;
        }
        self.lmid[BIQS_RESO] = 0.5 + self.lmid[BIQS_NONLIN] * 0.5 + f64::sqrt(self.lmid[BIQS_FREQ])
            - (1.0 - f64::powf(1.0 - f64::from(control_lm_reso), 2.0))
            + 0.5
            + self.lmid[BIQS_NONLIN] * 0.5;
        k = f64::tan(std::f64::consts::PI * self.lmid[BIQS_FREQ]);
        norm = 1.0 / (1.0 + k / (self.lmid[BIQS_RESO] * 1.93185165) + k * k);
        self.lmid[BIQS_A0] = k / (self.lmid[BIQS_RESO] * 1.93185165) * norm;
        self.lmid[BIQS_B1] = 2.0 * (k * k - 1.0) * norm;
        self.lmid[BIQS_B2] = (1.0 - k / (self.lmid[BIQS_RESO] * 1.93185165) + k * k) * norm;
        norm = 1.0 / (1.0 + k / (self.lmid[BIQS_RESO] * 0.70710678) + k * k);
        self.lmid[BIQS_C0] = k / (self.lmid[BIQS_RESO] * 0.70710678) * norm;
        self.lmid[BIQS_D1] = 2.0 * (k * k - 1.0) * norm;
        self.lmid[BIQS_D2] = (1.0 - k / (self.lmid[BIQS_RESO] * 0.70710678) + k * k) * norm;
        norm = 1.0 / (1.0 + k / (self.lmid[BIQS_RESO] * 0.51763809) + k * k);
        self.lmid[BIQS_E0] = k / (self.lmid[BIQS_RESO] * 0.51763809) * norm;
        self.lmid[BIQS_F1] = 2.0 * (k * k - 1.0) * norm;
        self.lmid[BIQS_F2] = (1.0 - k / (self.lmid[BIQS_RESO] * 0.51763809) + k * k) * norm;
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            self.high[BIQS_OUT_L] = input_sample_l * f64::abs(self.high[BIQS_LEVEL]);
            self.high[BIQS_DIS] = f64::abs(
                self.high[BIQS_A0] * (1.0 + self.high[BIQS_OUT_L] * self.high[BIQS_NONLIN]),
            );
            if self.high[BIQS_DIS] > 1.0 {
                self.high[BIQS_DIS] = 1.0;
            }
            self.high[BIQS_TEMP] =
                self.high[BIQS_OUT_L] * self.high[BIQS_DIS] + self.high[BIQS_A_L1];
            self.high[BIQS_A_L1] = self.high[BIQS_A_L2] - self.high[BIQS_TEMP] * self.high[BIQS_B1];
            self.high[BIQS_A_L2] = self.high[BIQS_OUT_L] * -self.high[BIQS_DIS]
                - self.high[BIQS_TEMP] * self.high[BIQS_B2];
            crate::biquad::bound_history::<16>(&mut self.high, BIQS_A_L1);
            self.high[BIQS_OUT_L] = self.high[BIQS_TEMP];
            self.high[BIQS_DIS] = f64::abs(
                self.high[BIQS_C0] * (1.0 + self.high[BIQS_OUT_L] * self.high[BIQS_NONLIN]),
            );
            if self.high[BIQS_DIS] > 1.0 {
                self.high[BIQS_DIS] = 1.0;
            }
            self.high[BIQS_TEMP] =
                self.high[BIQS_OUT_L] * self.high[BIQS_DIS] + self.high[BIQS_C_L1];
            self.high[BIQS_C_L1] = self.high[BIQS_C_L2] - self.high[BIQS_TEMP] * self.high[BIQS_D1];
            self.high[BIQS_C_L2] = self.high[BIQS_OUT_L] * -self.high[BIQS_DIS]
                - self.high[BIQS_TEMP] * self.high[BIQS_D2];
            crate::biquad::bound_history::<16>(&mut self.high, BIQS_C_L1);
            self.high[BIQS_OUT_L] = self.high[BIQS_TEMP];
            self.high[BIQS_DIS] = f64::abs(
                self.high[BIQS_E0] * (1.0 + self.high[BIQS_OUT_L] * self.high[BIQS_NONLIN]),
            );
            if self.high[BIQS_DIS] > 1.0 {
                self.high[BIQS_DIS] = 1.0;
            }
            self.high[BIQS_TEMP] =
                self.high[BIQS_OUT_L] * self.high[BIQS_DIS] + self.high[BIQS_E_L1];
            self.high[BIQS_E_L1] = self.high[BIQS_E_L2] - self.high[BIQS_TEMP] * self.high[BIQS_F1];
            self.high[BIQS_E_L2] = self.high[BIQS_OUT_L] * -self.high[BIQS_DIS]
                - self.high[BIQS_TEMP] * self.high[BIQS_F2];
            crate::biquad::bound_history::<16>(&mut self.high, BIQS_E_L1);
            self.high[BIQS_OUT_L] = self.high[BIQS_TEMP];
            self.high[BIQS_OUT_L] *= self.high[BIQS_LEVEL];
            if self.high[BIQS_LEVEL] > 1.0 {
                self.high[BIQS_OUT_L] *= self.high[BIQS_LEVEL];
            }
            self.hmid[BIQS_OUT_L] = input_sample_l * f64::abs(self.hmid[BIQS_LEVEL]);
            self.hmid[BIQS_DIS] = f64::abs(
                self.hmid[BIQS_A0] * (1.0 + self.hmid[BIQS_OUT_L] * self.hmid[BIQS_NONLIN]),
            );
            if self.hmid[BIQS_DIS] > 1.0 {
                self.hmid[BIQS_DIS] = 1.0;
            }
            self.hmid[BIQS_TEMP] =
                self.hmid[BIQS_OUT_L] * self.hmid[BIQS_DIS] + self.hmid[BIQS_A_L1];
            self.hmid[BIQS_A_L1] = self.hmid[BIQS_A_L2] - self.hmid[BIQS_TEMP] * self.hmid[BIQS_B1];
            self.hmid[BIQS_A_L2] = self.hmid[BIQS_OUT_L] * -self.hmid[BIQS_DIS]
                - self.hmid[BIQS_TEMP] * self.hmid[BIQS_B2];
            crate::biquad::bound_history::<16>(&mut self.hmid, BIQS_A_L1);
            self.hmid[BIQS_OUT_L] = self.hmid[BIQS_TEMP];
            self.hmid[BIQS_DIS] = f64::abs(
                self.hmid[BIQS_C0] * (1.0 + self.hmid[BIQS_OUT_L] * self.hmid[BIQS_NONLIN]),
            );
            if self.hmid[BIQS_DIS] > 1.0 {
                self.hmid[BIQS_DIS] = 1.0;
            }
            self.hmid[BIQS_TEMP] =
                self.hmid[BIQS_OUT_L] * self.hmid[BIQS_DIS] + self.hmid[BIQS_C_L1];
            self.hmid[BIQS_C_L1] = self.hmid[BIQS_C_L2] - self.hmid[BIQS_TEMP] * self.hmid[BIQS_D1];
            self.hmid[BIQS_C_L2] = self.hmid[BIQS_OUT_L] * -self.hmid[BIQS_DIS]
                - self.hmid[BIQS_TEMP] * self.hmid[BIQS_D2];
            crate::biquad::bound_history::<16>(&mut self.hmid, BIQS_C_L1);
            self.hmid[BIQS_OUT_L] = self.hmid[BIQS_TEMP];
            self.hmid[BIQS_DIS] = f64::abs(
                self.hmid[BIQS_E0] * (1.0 + self.hmid[BIQS_OUT_L] * self.hmid[BIQS_NONLIN]),
            );
            if self.hmid[BIQS_DIS] > 1.0 {
                self.hmid[BIQS_DIS] = 1.0;
            }
            self.hmid[BIQS_TEMP] =
                self.hmid[BIQS_OUT_L] * self.hmid[BIQS_DIS] + self.hmid[BIQS_E_L1];
            self.hmid[BIQS_E_L1] = self.hmid[BIQS_E_L2] - self.hmid[BIQS_TEMP] * self.hmid[BIQS_F1];
            self.hmid[BIQS_E_L2] = self.hmid[BIQS_OUT_L] * -self.hmid[BIQS_DIS]
                - self.hmid[BIQS_TEMP] * self.hmid[BIQS_F2];
            crate::biquad::bound_history::<16>(&mut self.hmid, BIQS_E_L1);
            self.hmid[BIQS_OUT_L] = self.hmid[BIQS_TEMP];
            self.hmid[BIQS_OUT_L] *= self.hmid[BIQS_LEVEL];
            if self.hmid[BIQS_LEVEL] > 1.0 {
                self.hmid[BIQS_OUT_L] *= self.hmid[BIQS_LEVEL];
            }
            self.lmid[BIQS_OUT_L] = input_sample_l * f64::abs(self.lmid[BIQS_LEVEL]);
            self.lmid[BIQS_DIS] = f64::abs(
                self.lmid[BIQS_A0] * (1.0 + self.lmid[BIQS_OUT_L] * self.lmid[BIQS_NONLIN]),
            );
            if self.lmid[BIQS_DIS] > 1.0 {
                self.lmid[BIQS_DIS] = 1.0;
            }
            self.lmid[BIQS_TEMP] =
                self.lmid[BIQS_OUT_L] * self.lmid[BIQS_DIS] + self.lmid[BIQS_A_L1];
            self.lmid[BIQS_A_L1] = self.lmid[BIQS_A_L2] - self.lmid[BIQS_TEMP] * self.lmid[BIQS_B1];
            self.lmid[BIQS_A_L2] = self.lmid[BIQS_OUT_L] * -self.lmid[BIQS_DIS]
                - self.lmid[BIQS_TEMP] * self.lmid[BIQS_B2];
            crate::biquad::bound_history::<16>(&mut self.lmid, BIQS_A_L1);
            self.lmid[BIQS_OUT_L] = self.lmid[BIQS_TEMP];
            self.lmid[BIQS_DIS] = f64::abs(
                self.lmid[BIQS_C0] * (1.0 + self.lmid[BIQS_OUT_L] * self.lmid[BIQS_NONLIN]),
            );
            if self.lmid[BIQS_DIS] > 1.0 {
                self.lmid[BIQS_DIS] = 1.0;
            }
            self.lmid[BIQS_TEMP] =
                self.lmid[BIQS_OUT_L] * self.lmid[BIQS_DIS] + self.lmid[BIQS_C_L1];
            self.lmid[BIQS_C_L1] = self.lmid[BIQS_C_L2] - self.lmid[BIQS_TEMP] * self.lmid[BIQS_D1];
            self.lmid[BIQS_C_L2] = self.lmid[BIQS_OUT_L] * -self.lmid[BIQS_DIS]
                - self.lmid[BIQS_TEMP] * self.lmid[BIQS_D2];
            crate::biquad::bound_history::<16>(&mut self.lmid, BIQS_C_L1);
            self.lmid[BIQS_OUT_L] = self.lmid[BIQS_TEMP];
            self.lmid[BIQS_DIS] = f64::abs(
                self.lmid[BIQS_E0] * (1.0 + self.lmid[BIQS_OUT_L] * self.lmid[BIQS_NONLIN]),
            );
            if self.lmid[BIQS_DIS] > 1.0 {
                self.lmid[BIQS_DIS] = 1.0;
            }
            self.lmid[BIQS_TEMP] =
                self.lmid[BIQS_OUT_L] * self.lmid[BIQS_DIS] + self.lmid[BIQS_E_L1];
            self.lmid[BIQS_E_L1] = self.lmid[BIQS_E_L2] - self.lmid[BIQS_TEMP] * self.lmid[BIQS_F1];
            self.lmid[BIQS_E_L2] = self.lmid[BIQS_OUT_L] * -self.lmid[BIQS_DIS]
                - self.lmid[BIQS_TEMP] * self.lmid[BIQS_F2];
            crate::biquad::bound_history::<16>(&mut self.lmid, BIQS_E_L1);
            self.lmid[BIQS_OUT_L] = self.lmid[BIQS_TEMP];
            self.lmid[BIQS_OUT_L] *= self.lmid[BIQS_LEVEL];
            if self.lmid[BIQS_LEVEL] > 1.0 {
                self.lmid[BIQS_OUT_L] *= self.lmid[BIQS_LEVEL];
            }
            self.high[BIQS_OUT_R] = input_sample_r * f64::abs(self.high[BIQS_LEVEL]);
            self.high[BIQS_DIS] = f64::abs(
                self.high[BIQS_A0] * (1.0 + self.high[BIQS_OUT_R] * self.high[BIQS_NONLIN]),
            );
            if self.high[BIQS_DIS] > 1.0 {
                self.high[BIQS_DIS] = 1.0;
            }
            self.high[BIQS_TEMP] =
                self.high[BIQS_OUT_R] * self.high[BIQS_DIS] + self.high[BIQS_A_R1];
            self.high[BIQS_A_R1] = self.high[BIQS_A_R2] - self.high[BIQS_TEMP] * self.high[BIQS_B1];
            self.high[BIQS_A_R2] = self.high[BIQS_OUT_R] * -self.high[BIQS_DIS]
                - self.high[BIQS_TEMP] * self.high[BIQS_B2];
            crate::biquad::bound_history::<16>(&mut self.high, BIQS_A_R1);
            self.high[BIQS_OUT_R] = self.high[BIQS_TEMP];
            self.high[BIQS_DIS] = f64::abs(
                self.high[BIQS_C0] * (1.0 + self.high[BIQS_OUT_R] * self.high[BIQS_NONLIN]),
            );
            if self.high[BIQS_DIS] > 1.0 {
                self.high[BIQS_DIS] = 1.0;
            }
            self.high[BIQS_TEMP] =
                self.high[BIQS_OUT_R] * self.high[BIQS_DIS] + self.high[BIQS_C_R1];
            self.high[BIQS_C_R1] = self.high[BIQS_C_R2] - self.high[BIQS_TEMP] * self.high[BIQS_D1];
            self.high[BIQS_C_R2] = self.high[BIQS_OUT_R] * -self.high[BIQS_DIS]
                - self.high[BIQS_TEMP] * self.high[BIQS_D2];
            crate::biquad::bound_history::<16>(&mut self.high, BIQS_C_R1);
            self.high[BIQS_OUT_R] = self.high[BIQS_TEMP];
            self.high[BIQS_DIS] = f64::abs(
                self.high[BIQS_E0] * (1.0 + self.high[BIQS_OUT_R] * self.high[BIQS_NONLIN]),
            );
            if self.high[BIQS_DIS] > 1.0 {
                self.high[BIQS_DIS] = 1.0;
            }
            self.high[BIQS_TEMP] =
                self.high[BIQS_OUT_R] * self.high[BIQS_DIS] + self.high[BIQS_E_R1];
            self.high[BIQS_E_R1] = self.high[BIQS_E_R2] - self.high[BIQS_TEMP] * self.high[BIQS_F1];
            self.high[BIQS_E_R2] = self.high[BIQS_OUT_R] * -self.high[BIQS_DIS]
                - self.high[BIQS_TEMP] * self.high[BIQS_F2];
            crate::biquad::bound_history::<16>(&mut self.high, BIQS_E_R1);
            self.high[BIQS_OUT_R] = self.high[BIQS_TEMP];
            self.high[BIQS_OUT_R] *= self.high[BIQS_LEVEL];
            if self.high[BIQS_LEVEL] > 1.0 {
                self.high[BIQS_OUT_R] *= self.high[BIQS_LEVEL];
            }
            self.hmid[BIQS_OUT_R] = input_sample_r * f64::abs(self.hmid[BIQS_LEVEL]);
            self.hmid[BIQS_DIS] = f64::abs(
                self.hmid[BIQS_A0] * (1.0 + self.hmid[BIQS_OUT_R] * self.hmid[BIQS_NONLIN]),
            );
            if self.hmid[BIQS_DIS] > 1.0 {
                self.hmid[BIQS_DIS] = 1.0;
            }
            self.hmid[BIQS_TEMP] =
                self.hmid[BIQS_OUT_R] * self.hmid[BIQS_DIS] + self.hmid[BIQS_A_R1];
            self.hmid[BIQS_A_R1] = self.hmid[BIQS_A_R2] - self.hmid[BIQS_TEMP] * self.hmid[BIQS_B1];
            self.hmid[BIQS_A_R2] = self.hmid[BIQS_OUT_R] * -self.hmid[BIQS_DIS]
                - self.hmid[BIQS_TEMP] * self.hmid[BIQS_B2];
            crate::biquad::bound_history::<16>(&mut self.hmid, BIQS_A_R1);
            self.hmid[BIQS_OUT_R] = self.hmid[BIQS_TEMP];
            self.hmid[BIQS_DIS] = f64::abs(
                self.hmid[BIQS_C0] * (1.0 + self.hmid[BIQS_OUT_R] * self.hmid[BIQS_NONLIN]),
            );
            if self.hmid[BIQS_DIS] > 1.0 {
                self.hmid[BIQS_DIS] = 1.0;
            }
            self.hmid[BIQS_TEMP] =
                self.hmid[BIQS_OUT_R] * self.hmid[BIQS_DIS] + self.hmid[BIQS_C_R1];
            self.hmid[BIQS_C_R1] = self.hmid[BIQS_C_R2] - self.hmid[BIQS_TEMP] * self.hmid[BIQS_D1];
            self.hmid[BIQS_C_R2] = self.hmid[BIQS_OUT_R] * -self.hmid[BIQS_DIS]
                - self.hmid[BIQS_TEMP] * self.hmid[BIQS_D2];
            crate::biquad::bound_history::<16>(&mut self.hmid, BIQS_C_R1);
            self.hmid[BIQS_OUT_R] = self.hmid[BIQS_TEMP];
            self.hmid[BIQS_DIS] = f64::abs(
                self.hmid[BIQS_E0] * (1.0 + self.hmid[BIQS_OUT_R] * self.hmid[BIQS_NONLIN]),
            );
            if self.hmid[BIQS_DIS] > 1.0 {
                self.hmid[BIQS_DIS] = 1.0;
            }
            self.hmid[BIQS_TEMP] =
                self.hmid[BIQS_OUT_R] * self.hmid[BIQS_DIS] + self.hmid[BIQS_E_R1];
            self.hmid[BIQS_E_R1] = self.hmid[BIQS_E_R2] - self.hmid[BIQS_TEMP] * self.hmid[BIQS_F1];
            self.hmid[BIQS_E_R2] = self.hmid[BIQS_OUT_R] * -self.hmid[BIQS_DIS]
                - self.hmid[BIQS_TEMP] * self.hmid[BIQS_F2];
            crate::biquad::bound_history::<16>(&mut self.hmid, BIQS_E_R1);
            self.hmid[BIQS_OUT_R] = self.hmid[BIQS_TEMP];
            self.hmid[BIQS_OUT_R] *= self.hmid[BIQS_LEVEL];
            if self.hmid[BIQS_LEVEL] > 1.0 {
                self.hmid[BIQS_OUT_R] *= self.hmid[BIQS_LEVEL];
            }
            self.lmid[BIQS_OUT_R] = input_sample_r * f64::abs(self.lmid[BIQS_LEVEL]);
            self.lmid[BIQS_DIS] = f64::abs(
                self.lmid[BIQS_A0] * (1.0 + self.lmid[BIQS_OUT_R] * self.lmid[BIQS_NONLIN]),
            );
            if self.lmid[BIQS_DIS] > 1.0 {
                self.lmid[BIQS_DIS] = 1.0;
            }
            self.lmid[BIQS_TEMP] =
                self.lmid[BIQS_OUT_R] * self.lmid[BIQS_DIS] + self.lmid[BIQS_A_R1];
            self.lmid[BIQS_A_R1] = self.lmid[BIQS_A_R2] - self.lmid[BIQS_TEMP] * self.lmid[BIQS_B1];
            self.lmid[BIQS_A_R2] = self.lmid[BIQS_OUT_R] * -self.lmid[BIQS_DIS]
                - self.lmid[BIQS_TEMP] * self.lmid[BIQS_B2];
            crate::biquad::bound_history::<16>(&mut self.lmid, BIQS_A_R1);
            self.lmid[BIQS_OUT_R] = self.lmid[BIQS_TEMP];
            self.lmid[BIQS_DIS] = f64::abs(
                self.lmid[BIQS_C0] * (1.0 + self.lmid[BIQS_OUT_R] * self.lmid[BIQS_NONLIN]),
            );
            if self.lmid[BIQS_DIS] > 1.0 {
                self.lmid[BIQS_DIS] = 1.0;
            }
            self.lmid[BIQS_TEMP] =
                self.lmid[BIQS_OUT_R] * self.lmid[BIQS_DIS] + self.lmid[BIQS_C_R1];
            self.lmid[BIQS_C_R1] = self.lmid[BIQS_C_R2] - self.lmid[BIQS_TEMP] * self.lmid[BIQS_D1];
            self.lmid[BIQS_C_R2] = self.lmid[BIQS_OUT_R] * -self.lmid[BIQS_DIS]
                - self.lmid[BIQS_TEMP] * self.lmid[BIQS_D2];
            crate::biquad::bound_history::<16>(&mut self.lmid, BIQS_C_R1);
            self.lmid[BIQS_OUT_R] = self.lmid[BIQS_TEMP];
            self.lmid[BIQS_DIS] = f64::abs(
                self.lmid[BIQS_E0] * (1.0 + self.lmid[BIQS_OUT_R] * self.lmid[BIQS_NONLIN]),
            );
            if self.lmid[BIQS_DIS] > 1.0 {
                self.lmid[BIQS_DIS] = 1.0;
            }
            self.lmid[BIQS_TEMP] =
                self.lmid[BIQS_OUT_R] * self.lmid[BIQS_DIS] + self.lmid[BIQS_E_R1];
            self.lmid[BIQS_E_R1] = self.lmid[BIQS_E_R2] - self.lmid[BIQS_TEMP] * self.lmid[BIQS_F1];
            self.lmid[BIQS_E_R2] = self.lmid[BIQS_OUT_R] * -self.lmid[BIQS_DIS]
                - self.lmid[BIQS_TEMP] * self.lmid[BIQS_F2];
            crate::biquad::bound_history::<16>(&mut self.lmid, BIQS_E_R1);
            self.lmid[BIQS_OUT_R] = self.lmid[BIQS_TEMP];
            self.lmid[BIQS_OUT_R] *= self.lmid[BIQS_LEVEL];
            if self.lmid[BIQS_LEVEL] > 1.0 {
                self.lmid[BIQS_OUT_R] *= self.lmid[BIQS_LEVEL];
            }
            let mut parametric: f64 =
                self.high[BIQS_OUT_L] + self.hmid[BIQS_OUT_L] + self.lmid[BIQS_OUT_L];
            input_sample_l += parametric * wet;
            parametric = self.high[BIQS_OUT_R] + self.hmid[BIQS_OUT_R] + self.lmid[BIQS_OUT_R];
            input_sample_r += parametric * wet;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
