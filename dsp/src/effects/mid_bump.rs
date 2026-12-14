//! MidBump · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "MidBump",
    "rsmidb",
    &[
        Parameter::new("High", 0.0),
        Parameter::new("HighF", 0.5),
        Parameter::new("HighQ", 0.5),
        Parameter::new("Mid", 0.0),
        Parameter::new("MidF", 0.5),
        Parameter::new("MidQ", 0.5),
        Parameter::new("Low", 0.0),
        Parameter::new("LowF", 0.5),
        Parameter::new("LowQ", 0.5),
    ],
);

const MBP_HIGH_NL: usize = 0;
const MBP_HIGH_OL: usize = 1;
const MBP_HIGH_AL: usize = 2;
const MBP_HIGH_BL: usize = 3;
const MBP_HIGH_CL: usize = 4;
const MBP_HIGH_LAST_L: usize = 5;
const MBP_MID_NL: usize = 6;
const MBP_MID_OL: usize = 7;
const MBP_MID_AL: usize = 8;
const MBP_MID_BL: usize = 9;
const MBP_MID_CL: usize = 10;
const MBP_MID_DL: usize = 11;
const MBP_LOW_NL: usize = 12;
const MBP_LOW_OL: usize = 13;
const MBP_LOW_AL: usize = 14;
const MBP_LOW_BL: usize = 15;
const MBP_LOW_CL: usize = 16;
const MBP_LOW_DL: usize = 17;
const MBP_LOW_EL: usize = 18;
const MBP_HIGH_NR: usize = 19;
const MBP_HIGH_OR: usize = 20;
const MBP_HIGH_AR: usize = 21;
const MBP_HIGH_BR: usize = 22;
const MBP_HIGH_CR: usize = 23;
const MBP_HIGH_LAST_R: usize = 24;
const MBP_MID_NR: usize = 25;
const MBP_MID_OR: usize = 26;
const MBP_MID_AR: usize = 27;
const MBP_MID_BR: usize = 28;
const MBP_MID_CR: usize = 29;
const MBP_MID_DR: usize = 30;
const MBP_LOW_NR: usize = 31;
const MBP_LOW_OR: usize = 32;
const MBP_LOW_AR: usize = 33;
const MBP_LOW_BR: usize = 34;
const MBP_LOW_CR: usize = 35;
const MBP_LOW_DR: usize = 36;
const MBP_LOW_ER: usize = 37;
#[derive(Debug)]
struct State {
    mbp: [f64; 38],
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            mbp: [0.0; 38],
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<9> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 9],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_high, control_high_f, control_high_q, control_mid, control_mid_f, control_mid_q, control_low, control_low_f, control_low_q] =
            params;
        let mut overallscale: f64 = 1.0;
        overallscale /= 48000.0;
        overallscale *= sample_rate;
        let oversample: bool = overallscale < 1.2;
        let mut high_g = f64::from(control_high);
        let mut high_f = f64::powf(f64::from(control_high_f) + 0.618, 2.0) / overallscale;
        let high_q: f64 = 0.51 - f64::from(control_high_q) * (high_g * 0.125 + 0.875) * 0.5;
        if high_g > 0.0 {
            high_g = f64::sqrt(f64::powf(high_g, 3.0) / high_f / high_q);
        }
        if oversample {
            high_f *= 0.5;
        }
        let mut mid_g = f64::from(control_mid);
        let mid_f = f64::powf(f64::from(control_mid_f) + 0.1, 3.0) * 0.07 / overallscale;
        let mid_q: f64 = 0.251 - f64::from(control_mid_q) * (mid_g * 0.125 + 0.875) * 0.25;
        if mid_g > 0.0 {
            mid_g = f64::sqrt(f64::powf(mid_g, 3.0) / mid_f / mid_q);
        }
        let mut low_g = f64::from(control_low);
        let low_f = f64::powf(f64::from(control_low_f) + 0.25, 4.0) * 0.00015 / overallscale;
        let low_q: f64 = 0.1251 - f64::from(control_low_q) * (low_g * 0.125 + 0.875) * 0.125;
        if low_g > 0.0 {
            low_g = f64::sqrt(f64::powf(low_g, 3.0) / low_f / low_q);
        }
        let mbp_pad: f64 = 1.0 / f64::min(1.0 + high_g + mid_g + low_g, 1.0);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut mbp_sample: f64 = input_sample_l;
            input_sample_l *= mbp_pad;
            if oversample {
                self.mbp[MBP_HIGH_NL] += high_f * self.mbp[MBP_HIGH_OL];
                self.mbp[MBP_HIGH_OL] = high_f
                    * (high_q * (self.mbp[MBP_HIGH_LAST_L] + mbp_sample) * 0.5)
                    - self.mbp[MBP_HIGH_NL]
                    - high_q * self.mbp[MBP_HIGH_OL]
                    + self.mbp[MBP_HIGH_OL];
                self.mbp[MBP_HIGH_AL] = 0.5 * self.mbp[MBP_HIGH_AL] + self.mbp[MBP_HIGH_OL];
                self.mbp[MBP_HIGH_BL] = 0.5 * self.mbp[MBP_HIGH_BL] + self.mbp[MBP_HIGH_AL];
                self.mbp[MBP_HIGH_CL] = 0.5 * self.mbp[MBP_HIGH_CL] + self.mbp[MBP_HIGH_BL];
                self.mbp[MBP_HIGH_LAST_L] = mbp_sample;
            }
            self.mbp[MBP_HIGH_NL] += high_f * self.mbp[MBP_HIGH_OL];
            self.mbp[MBP_HIGH_OL] = high_f * (high_q * mbp_sample)
                - self.mbp[MBP_HIGH_NL]
                - high_q * self.mbp[MBP_HIGH_OL]
                + self.mbp[MBP_HIGH_OL];
            self.mbp[MBP_HIGH_AL] = 0.5 * self.mbp[MBP_HIGH_AL] + self.mbp[MBP_HIGH_OL];
            self.mbp[MBP_HIGH_BL] = 0.5 * self.mbp[MBP_HIGH_BL] + self.mbp[MBP_HIGH_AL];
            self.mbp[MBP_HIGH_CL] = 0.5 * self.mbp[MBP_HIGH_CL] + self.mbp[MBP_HIGH_BL];
            input_sample_l +=
                crate::mid_bump::band(&mut self.mbp[MBP_HIGH_NL..=MBP_HIGH_CL], high_g);
            self.mbp[MBP_MID_NL] += mid_f * self.mbp[MBP_MID_OL];
            self.mbp[MBP_MID_OL] =
                mid_f * (mid_q * mbp_sample) - self.mbp[MBP_MID_NL] - mid_q * self.mbp[MBP_MID_OL]
                    + self.mbp[MBP_MID_OL];
            self.mbp[MBP_MID_AL] = 0.5 * self.mbp[MBP_MID_AL] + self.mbp[MBP_MID_OL];
            self.mbp[MBP_MID_BL] = 0.5 * self.mbp[MBP_MID_BL] + self.mbp[MBP_MID_AL];
            self.mbp[MBP_MID_CL] = 0.5 * self.mbp[MBP_MID_CL] + self.mbp[MBP_MID_BL];
            self.mbp[MBP_MID_DL] = 0.5 * self.mbp[MBP_MID_DL] + self.mbp[MBP_MID_CL];
            input_sample_l += crate::mid_bump::band(&mut self.mbp[MBP_MID_NL..=MBP_MID_DL], mid_g);
            self.mbp[MBP_LOW_NL] += low_f * self.mbp[MBP_LOW_OL];
            self.mbp[MBP_LOW_OL] =
                low_f * (low_q * mbp_sample) - self.mbp[MBP_LOW_NL] - low_q * self.mbp[MBP_LOW_OL]
                    + self.mbp[MBP_LOW_OL];
            self.mbp[MBP_LOW_AL] = 0.5 * self.mbp[MBP_LOW_AL] + self.mbp[MBP_LOW_OL];
            self.mbp[MBP_LOW_BL] = 0.5 * self.mbp[MBP_LOW_BL] + self.mbp[MBP_LOW_AL];
            self.mbp[MBP_LOW_CL] = 0.5 * self.mbp[MBP_LOW_CL] + self.mbp[MBP_LOW_BL];
            self.mbp[MBP_LOW_DL] = 0.5 * self.mbp[MBP_LOW_DL] + self.mbp[MBP_LOW_CL];
            self.mbp[MBP_LOW_EL] = 0.5 * self.mbp[MBP_LOW_EL] + self.mbp[MBP_LOW_DL];
            input_sample_l += crate::mid_bump::band(&mut self.mbp[MBP_LOW_NL..=MBP_LOW_EL], low_g);
            mbp_sample = input_sample_r;
            input_sample_r *= mbp_pad;
            if oversample {
                self.mbp[MBP_HIGH_NR] += high_f * self.mbp[MBP_HIGH_OR];
                self.mbp[MBP_HIGH_OR] = high_f
                    * (high_q * (self.mbp[MBP_HIGH_LAST_R] + mbp_sample) * 0.5)
                    - self.mbp[MBP_HIGH_NR]
                    - high_q * self.mbp[MBP_HIGH_OR]
                    + self.mbp[MBP_HIGH_OR];
                self.mbp[MBP_HIGH_AR] = 0.5 * self.mbp[MBP_HIGH_AR] + self.mbp[MBP_HIGH_OR];
                self.mbp[MBP_HIGH_BR] = 0.5 * self.mbp[MBP_HIGH_BR] + self.mbp[MBP_HIGH_AR];
                self.mbp[MBP_HIGH_CR] = 0.5 * self.mbp[MBP_HIGH_CR] + self.mbp[MBP_HIGH_BR];
                self.mbp[MBP_HIGH_LAST_R] = mbp_sample;
            }
            self.mbp[MBP_HIGH_NR] += high_f * self.mbp[MBP_HIGH_OR];
            self.mbp[MBP_HIGH_OR] = high_f * (high_q * mbp_sample)
                - self.mbp[MBP_HIGH_NR]
                - high_q * self.mbp[MBP_HIGH_OR]
                + self.mbp[MBP_HIGH_OR];
            self.mbp[MBP_HIGH_AR] = 0.5 * self.mbp[MBP_HIGH_AR] + self.mbp[MBP_HIGH_OR];
            self.mbp[MBP_HIGH_BR] = 0.5 * self.mbp[MBP_HIGH_BR] + self.mbp[MBP_HIGH_AR];
            self.mbp[MBP_HIGH_CR] = 0.5 * self.mbp[MBP_HIGH_CR] + self.mbp[MBP_HIGH_BR];
            input_sample_r +=
                crate::mid_bump::band(&mut self.mbp[MBP_HIGH_NR..=MBP_HIGH_CR], high_g);
            self.mbp[MBP_MID_NR] += mid_f * self.mbp[MBP_MID_OR];
            self.mbp[MBP_MID_OR] =
                mid_f * (mid_q * mbp_sample) - self.mbp[MBP_MID_NR] - mid_q * self.mbp[MBP_MID_OR]
                    + self.mbp[MBP_MID_OR];
            self.mbp[MBP_MID_AR] = 0.5 * self.mbp[MBP_MID_AR] + self.mbp[MBP_MID_OR];
            self.mbp[MBP_MID_BR] = 0.5 * self.mbp[MBP_MID_BR] + self.mbp[MBP_MID_AR];
            self.mbp[MBP_MID_CR] = 0.5 * self.mbp[MBP_MID_CR] + self.mbp[MBP_MID_BR];
            self.mbp[MBP_MID_DR] = 0.5 * self.mbp[MBP_MID_DR] + self.mbp[MBP_MID_CR];
            input_sample_r += crate::mid_bump::band(&mut self.mbp[MBP_MID_NR..=MBP_MID_DR], mid_g);
            self.mbp[MBP_LOW_NR] += low_f * self.mbp[MBP_LOW_OR];
            self.mbp[MBP_LOW_OR] =
                low_f * (low_q * mbp_sample) - self.mbp[MBP_LOW_NR] - low_q * self.mbp[MBP_LOW_OR]
                    + self.mbp[MBP_LOW_OR];
            self.mbp[MBP_LOW_AR] = 0.5 * self.mbp[MBP_LOW_AR] + self.mbp[MBP_LOW_OR];
            self.mbp[MBP_LOW_BR] = 0.5 * self.mbp[MBP_LOW_BR] + self.mbp[MBP_LOW_AR];
            self.mbp[MBP_LOW_CR] = 0.5 * self.mbp[MBP_LOW_CR] + self.mbp[MBP_LOW_BR];
            self.mbp[MBP_LOW_DR] = 0.5 * self.mbp[MBP_LOW_DR] + self.mbp[MBP_LOW_CR];
            self.mbp[MBP_LOW_ER] = 0.5 * self.mbp[MBP_LOW_ER] + self.mbp[MBP_LOW_DR];
            input_sample_r += crate::mid_bump::band(&mut self.mbp[MBP_LOW_NR..=MBP_LOW_ER], low_g);
            [*left_sample, *right_sample] = self
                .noise
                .output_decorrelated([input_sample_l, input_sample_r], precision);
        }
    }
}
