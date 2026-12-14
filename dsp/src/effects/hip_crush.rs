//! HipCrush · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "HipCrush",
    "rshpch",
    &[
        Parameter::new("Hi Freq", 0.5).unit("High"),
        Parameter::new("High", 0.0),
        Parameter::new("HiCrush", 0.5),
        Parameter::new("MidFreq", 0.5).unit("Mid"),
        Parameter::new("Mid", 0.0),
        Parameter::new("MdCrush", 0.5),
        Parameter::new("Lo Freq", 0.5).unit("Low"),
        Parameter::new("Low", 0.0),
        Parameter::new("LoCrush", 0.5),
        Parameter::new("Dry/Wet", 1.0).unit("Wet"),
    ],
);

const BIQS_FREQ: usize = 0;
const BIQS_RESO: usize = 1;
const BIQS_LEVEL: usize = 2;
const BIQS_TEMP: usize = 3;
const BIQS_BIT: usize = 4;
const BIQS_A0: usize = 5;
const BIQS_B1: usize = 7;
const BIQS_B2: usize = 8;
const BIQS_C0: usize = 9;
const BIQS_D1: usize = 11;
const BIQS_D2: usize = 12;
const BIQS_A_L1: usize = 13;
const BIQS_A_L2: usize = 14;
const BIQS_A_R1: usize = 15;
const BIQS_A_R2: usize = 16;
const BIQS_C_L1: usize = 17;
const BIQS_C_L2: usize = 18;
const BIQS_C_R1: usize = 19;
const BIQS_C_R2: usize = 20;
const BIQS_OUT_L: usize = 21;
const BIQS_OUT_R: usize = 22;
#[derive(Debug, Default)]
struct State {
    high: [f64; 23],
    hmid: [f64; 23],
    lmid: [f64; 23],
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
        let &[control_hi_freq, control_high, control_hi_crush, control_mid_freq, control_mid, control_md_crush, control_lo_freq, control_low, control_lo_crush, control_dry_wet] =
            params;
        self.high[BIQS_FREQ] =
            (f64::powf(f64::from(control_hi_freq), 3.0) * 16000.0 + 1000.0) / sample_rate;
        if self.high[BIQS_FREQ] < 0.0001 {
            self.high[BIQS_FREQ] = 0.0001;
        }
        self.high[BIQS_BIT] = f64::from(control_hi_crush) * 2.0 - 1.0;
        self.high[BIQS_LEVEL] =
            (1.0 - f64::powf(1.0 - f64::from(control_high), 2.0)) * 1.618033988749895;
        self.high[BIQS_RESO] = f64::powf(f64::from(control_high) + 0.6180339887498949, 2.0);
        let mut k = f64::tan(std::f64::consts::PI * self.high[BIQS_FREQ]);
        let mut norm: f64 = 1.0 / (1.0 + k / (self.high[BIQS_RESO] * 0.6180339887498949) + k * k);
        self.high[BIQS_A0] = k / (self.high[BIQS_RESO] * 0.6180339887498949) * norm;
        self.high[BIQS_B1] = 2.0 * (k * k - 1.0) * norm;
        self.high[BIQS_B2] = (1.0 - k / (self.high[BIQS_RESO] * 0.6180339887498949) + k * k) * norm;
        norm = 1.0 / (1.0 + k / (self.high[BIQS_RESO] * 1.618033988749895) + k * k);
        self.high[BIQS_C0] = k / (self.high[BIQS_RESO] * 1.618033988749895) * norm;
        self.high[BIQS_D1] = 2.0 * (k * k - 1.0) * norm;
        self.high[BIQS_D2] = (1.0 - k / (self.high[BIQS_RESO] * 1.618033988749895) + k * k) * norm;
        self.hmid[BIQS_FREQ] =
            (f64::powf(f64::from(control_mid_freq), 3.0) * 7000.0 + 300.0) / sample_rate;
        if self.hmid[BIQS_FREQ] < 0.0001 {
            self.hmid[BIQS_FREQ] = 0.0001;
        }
        self.hmid[BIQS_BIT] = f64::from(control_md_crush) * 2.0 - 1.0;
        self.hmid[BIQS_LEVEL] =
            (1.0 - f64::powf(1.0 - f64::from(control_mid), 2.0)) * 1.618033988749895;
        self.hmid[BIQS_RESO] = f64::powf(f64::from(control_mid) + 0.6180339887498949, 2.0);
        k = f64::tan(std::f64::consts::PI * self.hmid[BIQS_FREQ]);
        norm = 1.0 / (1.0 + k / (self.hmid[BIQS_RESO] * 0.6180339887498949) + k * k);
        self.hmid[BIQS_A0] = k / (self.hmid[BIQS_RESO] * 0.6180339887498949) * norm;
        self.hmid[BIQS_B1] = 2.0 * (k * k - 1.0) * norm;
        self.hmid[BIQS_B2] = (1.0 - k / (self.hmid[BIQS_RESO] * 0.6180339887498949) + k * k) * norm;
        norm = 1.0 / (1.0 + k / (self.hmid[BIQS_RESO] * 1.618033988749895) + k * k);
        self.hmid[BIQS_C0] = k / (self.hmid[BIQS_RESO] * 1.618033988749895) * norm;
        self.hmid[BIQS_D1] = 2.0 * (k * k - 1.0) * norm;
        self.hmid[BIQS_D2] = (1.0 - k / (self.hmid[BIQS_RESO] * 1.618033988749895) + k * k) * norm;
        self.lmid[BIQS_FREQ] =
            (f64::powf(f64::from(control_lo_freq), 3.0) * 3000.0 + 20.0) / sample_rate;
        if self.lmid[BIQS_FREQ] < 1e-05 {
            self.lmid[BIQS_FREQ] = 1e-05;
        }
        self.lmid[BIQS_BIT] = f64::from(control_lo_crush) * 2.0 - 1.0;
        self.lmid[BIQS_LEVEL] =
            (1.0 - f64::powf(1.0 - f64::from(control_low), 2.0)) * 1.618033988749895;
        self.lmid[BIQS_RESO] = f64::powf(f64::from(control_low) + 0.6180339887498949, 2.0);
        k = f64::tan(std::f64::consts::PI * self.lmid[BIQS_FREQ]);
        norm = 1.0 / (1.0 + k / (self.lmid[BIQS_RESO] * 0.6180339887498949) + k * k);
        self.lmid[BIQS_A0] = k / (self.lmid[BIQS_RESO] * 0.6180339887498949) * norm;
        self.lmid[BIQS_B1] = 2.0 * (k * k - 1.0) * norm;
        self.lmid[BIQS_B2] = (1.0 - k / (self.lmid[BIQS_RESO] * 0.6180339887498949) + k * k) * norm;
        norm = 1.0 / (1.0 + k / (self.lmid[BIQS_RESO] * 1.618033988749895) + k * k);
        self.lmid[BIQS_C0] = k / (self.lmid[BIQS_RESO] * 1.618033988749895) * norm;
        self.lmid[BIQS_D1] = 2.0 * (k * k - 1.0) * norm;
        self.lmid[BIQS_D2] = (1.0 - k / (self.lmid[BIQS_RESO] * 1.618033988749895) + k * k) * norm;
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            self.high[BIQS_OUT_L] = input_sample_l * f64::abs(self.high[BIQS_LEVEL]);
            self.high[BIQS_TEMP] =
                self.high[BIQS_OUT_L] * self.high[BIQS_A0] + self.high[BIQS_A_L1];
            self.high[BIQS_A_L1] = self.high[BIQS_A_L2] - self.high[BIQS_TEMP] * self.high[BIQS_B1];
            self.high[BIQS_A_L2] = self.high[BIQS_OUT_L] * -self.high[BIQS_A0]
                - self.high[BIQS_TEMP] * self.high[BIQS_B2];
            self.high[BIQS_OUT_L] = self.high[BIQS_TEMP];
            if self.high[BIQS_BIT] != 0.0 {
                let mut bit_factor: f64 = self.high[BIQS_BIT];
                let crush_gate: bool = bit_factor < 0.0;
                bit_factor = f64::powf(2.0, ((1.0 - f64::abs(bit_factor)) * 16.0).clamp(0.5, 16.0));
                self.high[BIQS_OUT_L] *= bit_factor;
                self.high[BIQS_OUT_L] = f64::floor(
                    self.high[BIQS_OUT_L] + (if crush_gate { 0.5 / bit_factor } else { 0.0 }),
                );
                self.high[BIQS_OUT_L] /= bit_factor;
            }
            self.high[BIQS_TEMP] =
                self.high[BIQS_OUT_L] * self.high[BIQS_C0] + self.high[BIQS_C_L1];
            self.high[BIQS_C_L1] = self.high[BIQS_C_L2] - self.high[BIQS_TEMP] * self.high[BIQS_D1];
            self.high[BIQS_C_L2] = self.high[BIQS_OUT_L] * -self.high[BIQS_C0]
                - self.high[BIQS_TEMP] * self.high[BIQS_D2];
            self.high[BIQS_OUT_L] = self.high[BIQS_TEMP];
            self.high[BIQS_OUT_L] *= self.high[BIQS_LEVEL];
            self.hmid[BIQS_OUT_L] = input_sample_l * f64::abs(self.hmid[BIQS_LEVEL]);
            self.hmid[BIQS_TEMP] =
                self.hmid[BIQS_OUT_L] * self.hmid[BIQS_A0] + self.hmid[BIQS_A_L1];
            self.hmid[BIQS_A_L1] = self.hmid[BIQS_A_L2] - self.hmid[BIQS_TEMP] * self.hmid[BIQS_B1];
            self.hmid[BIQS_A_L2] = self.hmid[BIQS_OUT_L] * -self.hmid[BIQS_A0]
                - self.hmid[BIQS_TEMP] * self.hmid[BIQS_B2];
            self.hmid[BIQS_OUT_L] = self.hmid[BIQS_TEMP];
            if self.hmid[BIQS_BIT] != 0.0 {
                let mut bit_factor: f64 = self.hmid[BIQS_BIT];
                let crush_gate: bool = bit_factor < 0.0;
                bit_factor = f64::powf(2.0, ((1.0 - f64::abs(bit_factor)) * 16.0).clamp(0.5, 16.0));
                self.hmid[BIQS_OUT_L] *= bit_factor;
                self.hmid[BIQS_OUT_L] = f64::floor(
                    self.hmid[BIQS_OUT_L] + (if crush_gate { 0.5 / bit_factor } else { 0.0 }),
                );
                self.hmid[BIQS_OUT_L] /= bit_factor;
            }
            self.hmid[BIQS_TEMP] =
                self.hmid[BIQS_OUT_L] * self.hmid[BIQS_C0] + self.hmid[BIQS_C_L1];
            self.hmid[BIQS_C_L1] = self.hmid[BIQS_C_L2] - self.hmid[BIQS_TEMP] * self.hmid[BIQS_D1];
            self.hmid[BIQS_C_L2] = self.hmid[BIQS_OUT_L] * -self.hmid[BIQS_C0]
                - self.hmid[BIQS_TEMP] * self.hmid[BIQS_D2];
            self.hmid[BIQS_OUT_L] = self.hmid[BIQS_TEMP];
            self.hmid[BIQS_OUT_L] *= self.hmid[BIQS_LEVEL];
            self.lmid[BIQS_OUT_L] = input_sample_l * f64::abs(self.lmid[BIQS_LEVEL]);
            self.lmid[BIQS_TEMP] =
                self.lmid[BIQS_OUT_L] * self.lmid[BIQS_A0] + self.lmid[BIQS_A_L1];
            self.lmid[BIQS_A_L1] = self.lmid[BIQS_A_L2] - self.lmid[BIQS_TEMP] * self.lmid[BIQS_B1];
            self.lmid[BIQS_A_L2] = self.lmid[BIQS_OUT_L] * -self.lmid[BIQS_A0]
                - self.lmid[BIQS_TEMP] * self.lmid[BIQS_B2];
            self.lmid[BIQS_OUT_L] = self.lmid[BIQS_TEMP];
            if self.lmid[BIQS_BIT] != 0.0 {
                let mut bit_factor: f64 = self.lmid[BIQS_BIT];
                let crush_gate: bool = bit_factor < 0.0;
                bit_factor = f64::powf(2.0, ((1.0 - f64::abs(bit_factor)) * 16.0).clamp(0.5, 16.0));
                self.lmid[BIQS_OUT_L] *= bit_factor;
                self.lmid[BIQS_OUT_L] = f64::floor(
                    self.lmid[BIQS_OUT_L] + (if crush_gate { 0.5 / bit_factor } else { 0.0 }),
                );
                self.lmid[BIQS_OUT_L] /= bit_factor;
            }
            self.lmid[BIQS_TEMP] =
                self.lmid[BIQS_OUT_L] * self.lmid[BIQS_C0] + self.lmid[BIQS_C_L1];
            self.lmid[BIQS_C_L1] = self.lmid[BIQS_C_L2] - self.lmid[BIQS_TEMP] * self.lmid[BIQS_D1];
            self.lmid[BIQS_C_L2] = self.lmid[BIQS_OUT_L] * -self.lmid[BIQS_C0]
                - self.lmid[BIQS_TEMP] * self.lmid[BIQS_D2];
            self.lmid[BIQS_OUT_L] = self.lmid[BIQS_TEMP];
            self.lmid[BIQS_OUT_L] *= self.lmid[BIQS_LEVEL];
            let parametric_l: f64 =
                self.high[BIQS_OUT_L] + self.hmid[BIQS_OUT_L] + self.lmid[BIQS_OUT_L];
            self.high[BIQS_OUT_R] = input_sample_r * f64::abs(self.high[BIQS_LEVEL]);
            self.high[BIQS_TEMP] =
                self.high[BIQS_OUT_R] * self.high[BIQS_A0] + self.high[BIQS_A_R1];
            self.high[BIQS_A_R1] = self.high[BIQS_A_R2] - self.high[BIQS_TEMP] * self.high[BIQS_B1];
            self.high[BIQS_A_R2] = self.high[BIQS_OUT_R] * -self.high[BIQS_A0]
                - self.high[BIQS_TEMP] * self.high[BIQS_B2];
            self.high[BIQS_OUT_R] = self.high[BIQS_TEMP];
            if self.high[BIQS_BIT] != 0.0 {
                let mut bit_factor: f64 = self.high[BIQS_BIT];
                let crush_gate: bool = bit_factor < 0.0;
                bit_factor = f64::powf(2.0, ((1.0 - f64::abs(bit_factor)) * 16.0).clamp(0.5, 16.0));
                self.high[BIQS_OUT_R] *= bit_factor;
                self.high[BIQS_OUT_R] = f64::floor(
                    self.high[BIQS_OUT_R] + (if crush_gate { 0.5 / bit_factor } else { 0.0 }),
                );
                self.high[BIQS_OUT_R] /= bit_factor;
            }
            self.high[BIQS_TEMP] =
                self.high[BIQS_OUT_R] * self.high[BIQS_C0] + self.high[BIQS_C_R1];
            self.high[BIQS_C_R1] = self.high[BIQS_C_R2] - self.high[BIQS_TEMP] * self.high[BIQS_D1];
            self.high[BIQS_C_R2] = self.high[BIQS_OUT_R] * -self.high[BIQS_C0]
                - self.high[BIQS_TEMP] * self.high[BIQS_D2];
            self.high[BIQS_OUT_R] = self.high[BIQS_TEMP];
            self.high[BIQS_OUT_R] *= self.high[BIQS_LEVEL];
            self.hmid[BIQS_OUT_R] = input_sample_r * f64::abs(self.hmid[BIQS_LEVEL]);
            self.hmid[BIQS_TEMP] =
                self.hmid[BIQS_OUT_R] * self.hmid[BIQS_A0] + self.hmid[BIQS_A_R1];
            self.hmid[BIQS_A_R1] = self.hmid[BIQS_A_R2] - self.hmid[BIQS_TEMP] * self.hmid[BIQS_B1];
            self.hmid[BIQS_A_R2] = self.hmid[BIQS_OUT_R] * -self.hmid[BIQS_A0]
                - self.hmid[BIQS_TEMP] * self.hmid[BIQS_B2];
            self.hmid[BIQS_OUT_R] = self.hmid[BIQS_TEMP];
            if self.hmid[BIQS_BIT] != 0.0 {
                let mut bit_factor: f64 = self.hmid[BIQS_BIT];
                let crush_gate: bool = bit_factor < 0.0;
                bit_factor = f64::powf(2.0, ((1.0 - f64::abs(bit_factor)) * 16.0).clamp(0.5, 16.0));
                self.hmid[BIQS_OUT_R] *= bit_factor;
                self.hmid[BIQS_OUT_R] = f64::floor(
                    self.hmid[BIQS_OUT_R] + (if crush_gate { 0.5 / bit_factor } else { 0.0 }),
                );
                self.hmid[BIQS_OUT_R] /= bit_factor;
            }
            self.hmid[BIQS_TEMP] =
                self.hmid[BIQS_OUT_R] * self.hmid[BIQS_C0] + self.hmid[BIQS_C_R1];
            self.hmid[BIQS_C_R1] = self.hmid[BIQS_C_R2] - self.hmid[BIQS_TEMP] * self.hmid[BIQS_D1];
            self.hmid[BIQS_C_R2] = self.hmid[BIQS_OUT_R] * -self.hmid[BIQS_C0]
                - self.hmid[BIQS_TEMP] * self.hmid[BIQS_D2];
            self.hmid[BIQS_OUT_R] = self.hmid[BIQS_TEMP];
            self.hmid[BIQS_OUT_R] *= self.hmid[BIQS_LEVEL];
            self.lmid[BIQS_OUT_R] = input_sample_r * f64::abs(self.lmid[BIQS_LEVEL]);
            self.lmid[BIQS_TEMP] =
                self.lmid[BIQS_OUT_R] * self.lmid[BIQS_A0] + self.lmid[BIQS_A_R1];
            self.lmid[BIQS_A_R1] = self.lmid[BIQS_A_R2] - self.lmid[BIQS_TEMP] * self.lmid[BIQS_B1];
            self.lmid[BIQS_A_R2] = self.lmid[BIQS_OUT_R] * -self.lmid[BIQS_A0]
                - self.lmid[BIQS_TEMP] * self.lmid[BIQS_B2];
            self.lmid[BIQS_OUT_R] = self.lmid[BIQS_TEMP];
            if self.lmid[BIQS_BIT] != 0.0 {
                let mut bit_factor: f64 = self.lmid[BIQS_BIT];
                let crush_gate: bool = bit_factor < 0.0;
                bit_factor = f64::powf(2.0, ((1.0 - f64::abs(bit_factor)) * 16.0).clamp(0.5, 16.0));
                self.lmid[BIQS_OUT_R] *= bit_factor;
                self.lmid[BIQS_OUT_R] = f64::floor(
                    self.lmid[BIQS_OUT_R] + (if crush_gate { 0.5 / bit_factor } else { 0.0 }),
                );
                self.lmid[BIQS_OUT_R] /= bit_factor;
            }
            self.lmid[BIQS_TEMP] =
                self.lmid[BIQS_OUT_R] * self.lmid[BIQS_C0] + self.lmid[BIQS_C_R1];
            self.lmid[BIQS_C_R1] = self.lmid[BIQS_C_R2] - self.lmid[BIQS_TEMP] * self.lmid[BIQS_D1];
            self.lmid[BIQS_C_R2] = self.lmid[BIQS_OUT_R] * -self.lmid[BIQS_C0]
                - self.lmid[BIQS_TEMP] * self.lmid[BIQS_D2];
            self.lmid[BIQS_OUT_R] = self.lmid[BIQS_TEMP];
            self.lmid[BIQS_OUT_R] *= self.lmid[BIQS_LEVEL];
            let parametric_r: f64 =
                self.high[BIQS_OUT_R] + self.hmid[BIQS_OUT_R] + self.lmid[BIQS_OUT_R];
            input_sample_l = dry_sample_l * (1.0 - wet) + parametric_l * wet;
            input_sample_r = dry_sample_r * (1.0 - wet) + parametric_r * wet;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
