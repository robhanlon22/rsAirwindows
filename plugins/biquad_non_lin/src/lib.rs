//! BiquadNonLin · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, biquad, noise, ramp};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BiquadNonLin",
    "rsbinl",
    &[
        Parameter::new("Type", 0.0),
        Parameter::new("Freq", 0.5).curve(biquad::frequency),
        Parameter::new("Q", 0.7071).curve(biquad::resonance),
        Parameter::new("NonLin", 0.0),
        Parameter::new("Inv/Wet", 1.0).linear(-1.0, 1.0),
    ],
);

const BIQ_FREQ: usize = 0;
const BIQ_RESO: usize = 1;
const BIQ_A0: usize = 2;
const BIQ_A1: usize = 3;
const BIQ_A2: usize = 4;
const BIQ_B1: usize = 5;
const BIQ_B2: usize = 6;
const BIQ_A_A0: usize = 7;
const BIQ_A_A1: usize = 8;
const BIQ_A_A2: usize = 9;
const BIQ_B_A1: usize = 10;
const BIQ_B_A2: usize = 11;
const BIQ_A_B0: usize = 12;
const BIQ_A_B1: usize = 13;
const BIQ_A_B2: usize = 14;
const BIQ_B_B1: usize = 15;
const BIQ_B_B2: usize = 16;
const BIQ_S_L1: usize = 17;
const BIQ_S_L2: usize = 18;
const BIQ_S_R1: usize = 19;
const BIQ_S_R2: usize = 20;
#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
    biquad: [f64; 21],
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[
            control_type_val,
            control_freq,
            control_q,
            control_non_lin,
            control_inv_wet,
        ] = params;
        let mut type_val: i32 = 0;
        if f64::from(control_type_val) > 0.5 {
            type_val = 1;
        }
        self.biquad[BIQ_FREQ] =
            (f64::from(control_freq * control_freq * control_freq) * 0.9999 + 0.0001) * 0.499;
        if self.biquad[BIQ_FREQ] < 0.0001 {
            self.biquad[BIQ_FREQ] = 0.0001;
        }
        self.biquad[BIQ_RESO] = f64::from(control_q * control_q * control_q) * 29.99 + 0.01;
        if self.biquad[BIQ_RESO] < 0.0001 {
            self.biquad[BIQ_RESO] = 0.0001;
        }
        let non_lin = f64::powf(f64::from(control_non_lin), 2.0);
        let wet = f64::from(control_inv_wet) * 2.0 - 1.0;
        self.biquad[BIQ_A_A0] = self.biquad[BIQ_A_B0];
        self.biquad[BIQ_A_A1] = self.biquad[BIQ_A_B1];
        self.biquad[BIQ_A_A2] = self.biquad[BIQ_A_B2];
        self.biquad[BIQ_B_A1] = self.biquad[BIQ_B_B1];
        self.biquad[BIQ_B_A2] = self.biquad[BIQ_B_B2];
        if type_val == 0 {
            let k = f64::tan(std::f64::consts::PI * self.biquad[BIQ_FREQ]);
            let norm: f64 = 1.0 / (1.0 + k / self.biquad[BIQ_RESO] + k * k);
            self.biquad[BIQ_A_B0] = k * k * norm;
            self.biquad[BIQ_A_B1] = 2.0 * self.biquad[BIQ_A_B0];
            self.biquad[BIQ_A_B2] = self.biquad[BIQ_A_B0];
            self.biquad[BIQ_B_B1] = 2.0 * (k * k - 1.0) * norm;
            self.biquad[BIQ_B_B2] = (1.0 - k / self.biquad[BIQ_RESO] + k * k) * norm;
        }
        if type_val == 1 {
            let k = f64::tan(std::f64::consts::PI * self.biquad[BIQ_FREQ]);
            let norm: f64 = 1.0 / (1.0 + k / self.biquad[BIQ_RESO] + k * k);
            self.biquad[BIQ_A_B0] = k / self.biquad[BIQ_RESO] * norm;
            self.biquad[BIQ_A_B1] = 0.0;
            self.biquad[BIQ_A_B2] = -self.biquad[BIQ_A_B0];
            self.biquad[BIQ_B_B1] = 2.0 * (k * k - 1.0) * norm;
            self.biquad[BIQ_B_B2] = (1.0 - k / self.biquad[BIQ_RESO] + k * k) * norm;
        }
        if self.biquad[BIQ_A_A0] == 0.0 {
            self.biquad[BIQ_A_A0] = self.biquad[BIQ_A_B0];
            self.biquad[BIQ_A_A1] = self.biquad[BIQ_A_B1];
            self.biquad[BIQ_A_A2] = self.biquad[BIQ_A_B2];
            self.biquad[BIQ_B_A1] = self.biquad[BIQ_B_B1];
            self.biquad[BIQ_B_A2] = self.biquad[BIQ_B_B2];
        }
        for (left_sample, right_sample, ramp) in ramp::frames(left, right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            self.biquad[BIQ_A0] = ramp.between(self.biquad[BIQ_A_A0], self.biquad[BIQ_A_B0]);
            self.biquad[BIQ_A1] = ramp.between(self.biquad[BIQ_A_A1], self.biquad[BIQ_A_B1]);
            self.biquad[BIQ_A2] = ramp.between(self.biquad[BIQ_A_A2], self.biquad[BIQ_A_B2]);
            self.biquad[BIQ_B1] = ramp.between(self.biquad[BIQ_B_A1], self.biquad[BIQ_B_B1]);
            self.biquad[BIQ_B2] = ramp.between(self.biquad[BIQ_B_A2], self.biquad[BIQ_B_B2]);
            let mut dia0 = f64::abs(self.biquad[BIQ_A0] * (1.0 + input_sample_l * non_lin));
            if dia0 > 1.0 {
                dia0 = 1.0;
            }
            let mut dia2: f64 = dia0;
            if type_val == 1 {
                dia2 = -dia2;
            }
            let mut temp_sample: f64 = input_sample_l * dia0 + self.biquad[BIQ_S_L1];
            self.biquad[BIQ_S_L1] = input_sample_l * self.biquad[BIQ_A1]
                - temp_sample * self.biquad[BIQ_B1]
                + self.biquad[BIQ_S_L2];
            self.biquad[BIQ_S_L2] = input_sample_l * dia2 - temp_sample * self.biquad[BIQ_B2];
            biquad::bound_history::<16>(&mut self.biquad, BIQ_S_L1);
            input_sample_l = temp_sample;
            input_sample_l *= wet;
            if wet > 0.0 {
                input_sample_l += dry_sample_l * (1.0 - wet);
            } else {
                input_sample_l += dry_sample_l;
            }
            dia0 = f64::abs(self.biquad[BIQ_A0] * (1.0 + input_sample_r * non_lin));
            if dia0 > 1.0 {
                dia0 = 1.0;
            }
            dia2 = dia0;
            if type_val == 1 {
                dia2 = -dia2;
            }
            temp_sample = input_sample_r * dia0 + self.biquad[BIQ_S_R1];
            self.biquad[BIQ_S_R1] = input_sample_r * self.biquad[BIQ_A1]
                - temp_sample * self.biquad[BIQ_B1]
                + self.biquad[BIQ_S_R2];
            self.biquad[BIQ_S_R2] = input_sample_r * dia2 - temp_sample * self.biquad[BIQ_B2];
            biquad::bound_history::<16>(&mut self.biquad, BIQ_S_R1);
            input_sample_r = temp_sample;
            input_sample_r *= wet;
            if wet > 0.0 {
                input_sample_r += dry_sample_r * (1.0 - wet);
            } else {
                input_sample_r += dry_sample_r;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
