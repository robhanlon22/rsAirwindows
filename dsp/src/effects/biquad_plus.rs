//! BiquadPlus · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BiquadPlus",
    "rsbiqp",
    &[
        Parameter::new("Type", 1.0).curve(crate::biquad::filter_type),
        Parameter::new("Freq", 0.5).curve(crate::biquad::frequency),
        Parameter::new("Q", 0.5).curve(crate::biquad::resonance),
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
    biquad: [f64; 21],
    noise: crate::noise::Stereo,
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
        let &[control_type_val, control_freq, control_q, control_inv_wet] = params;
        let mut sample_frames = left.len() as i32;
        let in_frames_to_process: i32 = sample_frames;
        let type_val: i32 = crate::biquad::filter_type(f64::from(control_type_val)) as i32;
        self.biquad[BIQ_FREQ] =
            f64::from(control_freq * control_freq * control_freq) * 20000.0 / sample_rate;
        if self.biquad[BIQ_FREQ] < 0.0001 {
            self.biquad[BIQ_FREQ] = 0.0001;
        }
        self.biquad[BIQ_RESO] = f64::from(control_q * control_q * control_q) * 29.99 + 0.01;
        if self.biquad[BIQ_RESO] < 0.0001 {
            self.biquad[BIQ_RESO] = 0.0001;
        }
        let wet = f64::from(control_inv_wet) * 2.0 - 1.0;
        self.biquad[BIQ_A_A0] = self.biquad[BIQ_A_B0];
        self.biquad[BIQ_A_A1] = self.biquad[BIQ_A_B1];
        self.biquad[BIQ_A_A2] = self.biquad[BIQ_A_B2];
        self.biquad[BIQ_B_A1] = self.biquad[BIQ_B_B1];
        self.biquad[BIQ_B_A2] = self.biquad[BIQ_B_B2];
        if type_val == 1 {
            let k = f64::tan(std::f64::consts::PI * self.biquad[BIQ_FREQ]);
            let norm: f64 = 1.0 / (1.0 + k / self.biquad[BIQ_RESO] + k * k);
            self.biquad[BIQ_A_B0] = k * k * norm;
            self.biquad[BIQ_A_B1] = 2.0 * self.biquad[BIQ_A_B0];
            self.biquad[BIQ_A_B2] = self.biquad[BIQ_A_B0];
            self.biquad[BIQ_B_B1] = 2.0 * (k * k - 1.0) * norm;
            self.biquad[BIQ_B_B2] = (1.0 - k / self.biquad[BIQ_RESO] + k * k) * norm;
        }
        if type_val == 2 {
            let k = f64::tan(std::f64::consts::PI * self.biquad[BIQ_FREQ]);
            let norm: f64 = 1.0 / (1.0 + k / self.biquad[BIQ_RESO] + k * k);
            self.biquad[BIQ_A_B0] = norm;
            self.biquad[BIQ_A_B1] = -2.0 * self.biquad[BIQ_A_B0];
            self.biquad[BIQ_A_B2] = self.biquad[BIQ_A_B0];
            self.biquad[BIQ_B_B1] = 2.0 * (k * k - 1.0) * norm;
            self.biquad[BIQ_B_B2] = (1.0 - k / self.biquad[BIQ_RESO] + k * k) * norm;
        }
        if type_val == 3 {
            let k = f64::tan(std::f64::consts::PI * self.biquad[BIQ_FREQ]);
            let norm: f64 = 1.0 / (1.0 + k / self.biquad[BIQ_RESO] + k * k);
            self.biquad[BIQ_A_B0] = k / self.biquad[BIQ_RESO] * norm;
            self.biquad[BIQ_A_B1] = 0.0;
            self.biquad[BIQ_A_B2] = -self.biquad[BIQ_A_B0];
            self.biquad[BIQ_B_B1] = 2.0 * (k * k - 1.0) * norm;
            self.biquad[BIQ_B_B2] = (1.0 - k / self.biquad[BIQ_RESO] + k * k) * norm;
        }
        if type_val == 4 {
            let k = f64::tan(std::f64::consts::PI * self.biquad[BIQ_FREQ]);
            let norm: f64 = 1.0 / (1.0 + k / self.biquad[BIQ_RESO] + k * k);
            self.biquad[BIQ_A_B0] = (1.0 + k * k) * norm;
            self.biquad[BIQ_A_B1] = 2.0 * (k * k - 1.0) * norm;
            self.biquad[BIQ_A_B2] = self.biquad[BIQ_A_B0];
            self.biquad[BIQ_B_B1] = self.biquad[BIQ_A_B1];
            self.biquad[BIQ_B_B2] = (1.0 - k / self.biquad[BIQ_RESO] + k * k) * norm;
        }
        if self.biquad[BIQ_A_A0] == 0.0 {
            self.biquad[BIQ_A_A0] = self.biquad[BIQ_A_B0];
            self.biquad[BIQ_A_A1] = self.biquad[BIQ_A_B1];
            self.biquad[BIQ_A_A2] = self.biquad[BIQ_A_B2];
            self.biquad[BIQ_B_A1] = self.biquad[BIQ_B_B1];
            self.biquad[BIQ_B_A2] = self.biquad[BIQ_B_B2];
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            sample_frames -= 1;
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            let buf: f64 = f64::from(sample_frames) / f64::from(in_frames_to_process);
            self.biquad[BIQ_A0] = self.biquad[BIQ_A_A0] * buf + self.biquad[BIQ_A_B0] * (1.0 - buf);
            self.biquad[BIQ_A1] = self.biquad[BIQ_A_A1] * buf + self.biquad[BIQ_A_B1] * (1.0 - buf);
            self.biquad[BIQ_A2] = self.biquad[BIQ_A_A2] * buf + self.biquad[BIQ_A_B2] * (1.0 - buf);
            self.biquad[BIQ_B1] = self.biquad[BIQ_B_A1] * buf + self.biquad[BIQ_B_B1] * (1.0 - buf);
            self.biquad[BIQ_B2] = self.biquad[BIQ_B_A2] * buf + self.biquad[BIQ_B_B2] * (1.0 - buf);
            let mut temp_sample: f64 = input_sample_l * self.biquad[BIQ_A0] + self.biquad[BIQ_S_L1];
            self.biquad[BIQ_S_L1] = input_sample_l * self.biquad[BIQ_A1]
                - temp_sample * self.biquad[BIQ_B1]
                + self.biquad[BIQ_S_L2];
            self.biquad[BIQ_S_L2] =
                input_sample_l * self.biquad[BIQ_A2] - temp_sample * self.biquad[BIQ_B2];
            input_sample_l = temp_sample;
            temp_sample = input_sample_r * self.biquad[BIQ_A0] + self.biquad[BIQ_S_R1];
            self.biquad[BIQ_S_R1] = input_sample_r * self.biquad[BIQ_A1]
                - temp_sample * self.biquad[BIQ_B1]
                + self.biquad[BIQ_S_R2];
            self.biquad[BIQ_S_R2] =
                input_sample_r * self.biquad[BIQ_A2] - temp_sample * self.biquad[BIQ_B2];
            input_sample_r = temp_sample;
            if wet < 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - f64::abs(wet));
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - f64::abs(wet));
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
