//! ZAcidLowpass · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ZAcidLowpass",
    "rszacd",
    &[
        Parameter::new("Cutoff", 0.5),
        Parameter::new("Over", 0.0),
        Parameter::new("Under", 1.0),
        Parameter::new("Meltdwn", 0.0),
        Parameter::new("Drive", 0.1),
        Parameter::new("Output", 1.0),
    ],
);

const BEZ_AL: usize = 0;
const BEZ_AR: usize = 1;
const BEZ_BL: usize = 2;
const BEZ_BR: usize = 3;
const BEZ_CL: usize = 4;
const BEZ_CR: usize = 5;
const BEZ_DL: usize = 6;
const BEZ_DR: usize = 7;
const BEZ_SAMP_L: usize = 8;
const BEZ_SAMP_R: usize = 9;
const BEZ_CYCLE: usize = 10;
#[derive(Debug)]
struct State {
    bez_a: [f64; 11],
    biquad_e: [f64; 15],
    biquad_f: [f64; 15],
    iir_sample_al: f64,
    iir_sample_ar: f64,
    cutoff_a: f64,
    cutoff_b: f64,
    over_a: f64,
    over_b: f64,
    under_a: f64,
    under_b: f64,
    meltdown_a: f64,
    meltdown_b: f64,
    in_trim_a: f64,
    in_trim_b: f64,
    out_trim_a: f64,
    out_trim_b: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            bez_a: [0.0; 11],
            biquad_e: [0.0; 15],
            biquad_f: [0.0; 15],
            iir_sample_al: 0.0,
            iir_sample_ar: 0.0,
            cutoff_a: 0.5,
            cutoff_b: 0.5,
            over_a: 0.0,
            over_b: 0.0,
            under_a: 1.0,
            under_b: 1.0,
            meltdown_a: 0.0,
            meltdown_b: 0.0,
            in_trim_a: 0.1,
            in_trim_b: 0.1,
            out_trim_a: 1.0,
            out_trim_b: 1.0,
            noise: crate::noise::Stereo::default(),
        };
        state.bez_a[BEZ_CYCLE] = 1.0;
        state
    }
}

impl Kernel<6> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_cutoff, control_over, control_under, control_meltdwn, control_drive, control_output] =
            params;
        let mut sample_frames = left.len() as i32;
        let in_frames_to_process: i32 = sample_frames;
        let overallscale = crate::math::scale(sample_rate);
        self.cutoff_a = self.cutoff_b;
        self.cutoff_b = f64::powf(f64::from(control_cutoff), 3.0) / overallscale;
        self.cutoff_b /= 2.0 / f64::powf(overallscale, 0.5 - (overallscale - 1.0) * 0.0375);
        self.cutoff_b = self.cutoff_b.clamp(0.0001, 1.0);
        self.over_a = self.over_b;
        self.over_b = f64::from(control_over);
        self.under_a = self.under_b;
        self.under_b = f64::from(control_under);
        self.meltdown_a = self.meltdown_b;
        self.meltdown_b = f64::from(control_meltdwn);
        self.in_trim_a = self.in_trim_b;
        self.in_trim_b = f64::from(control_drive) * 10.0;
        self.in_trim_b *= self.in_trim_b;
        self.in_trim_b *= self.in_trim_b;
        self.out_trim_a = self.out_trim_b;
        self.out_trim_b = f64::from(control_output);
        let iir_amount_a: f64 = 0.00069 / overallscale;
        self.biquad_f[0] = {
            self.biquad_e[0] = 15500.0 / sample_rate;
            self.biquad_e[0]
        };
        self.biquad_f[1] = {
            self.biquad_e[1] = 0.935;
            self.biquad_e[1]
        };
        let k = f64::tan(std::f64::consts::PI * self.biquad_e[0]);
        let norm: f64 = 1.0 / (1.0 + k / self.biquad_e[1] + k * k);
        self.biquad_e[2] = k * k * norm;
        self.biquad_e[3] = 2.0 * self.biquad_e[2];
        self.biquad_e[4] = self.biquad_e[2];
        self.biquad_e[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_e[6] = (1.0 - k / self.biquad_e[1] + k * k) * norm;
        for x in 0i32..7 {
            self.biquad_f[x as usize] = self.biquad_e[x as usize];
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            sample_frames -= 1;
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let temp: f64 = f64::from(sample_frames) / f64::from(in_frames_to_process);
            let cutoff: f64 = self.cutoff_a * temp + self.cutoff_b * (1.0 - temp);
            let over: f64 = self.over_a * temp + self.over_b * (1.0 - temp);
            let under: f64 = self.under_a * temp + self.under_b * (1.0 - temp);
            let meltdown: f64 = self.meltdown_a * temp + self.meltdown_b * (1.0 - temp);
            let in_trim: f64 = self.in_trim_a * temp + self.in_trim_b * (1.0 - temp);
            let out_trim: f64 = self.out_trim_a * temp + self.out_trim_b * (1.0 - temp);
            let acid_trim: f64 = 1.0 - f64::powf(cutoff * 0.5, 1.0 / (cutoff * 0.5));
            self.bez_a[BEZ_CYCLE] += cutoff;
            self.bez_a[BEZ_SAMP_L] += input_sample_l * cutoff;
            self.bez_a[BEZ_SAMP_R] += input_sample_r * cutoff;
            if self.bez_a[BEZ_CYCLE] > 1.0 {
                self.bez_a[BEZ_CYCLE] -= 1.0;
                self.bez_a[BEZ_DL] = self.bez_a[BEZ_CL];
                self.bez_a[BEZ_CL] = self.bez_a[BEZ_BL];
                self.bez_a[BEZ_BL] = self.bez_a[BEZ_AL];
                self.bez_a[BEZ_AL] =
                    self.bez_a[BEZ_SAMP_L] * (1.0 - meltdown) + input_sample_l * meltdown;
                self.bez_a[BEZ_SAMP_L] = 0.0;
                self.bez_a[BEZ_DR] = self.bez_a[BEZ_CR];
                self.bez_a[BEZ_CR] = self.bez_a[BEZ_BR];
                self.bez_a[BEZ_BR] = self.bez_a[BEZ_AR];
                self.bez_a[BEZ_AR] =
                    self.bez_a[BEZ_SAMP_R] * (1.0 - meltdown) + input_sample_r * meltdown;
                self.bez_a[BEZ_SAMP_R] = 0.0;
            }
            let x_: f64 = self.bez_a[BEZ_CYCLE] * acid_trim;
            let mut mid_l: f64 = self.bez_a[BEZ_DL] * f64::powf(1.0 - x_, 3.0);
            mid_l += self.bez_a[BEZ_CL] * 3.0 * f64::powf(1.0 - x_, 2.0) * x_;
            mid_l += self.bez_a[BEZ_BL] * 3.0 * (1.0 - x_) * x_ * x_;
            mid_l += self.bez_a[BEZ_AL] * f64::powf(x_, 3.0);
            input_sample_l = mid_l * under + (input_sample_l - mid_l) * over;
            let mut mid_r: f64 = self.bez_a[BEZ_DR] * f64::powf(1.0 - x_, 3.0);
            mid_r += self.bez_a[BEZ_CR] * 3.0 * f64::powf(1.0 - x_, 2.0) * x_;
            mid_r += self.bez_a[BEZ_BR] * 3.0 * (1.0 - x_) * x_ * x_;
            mid_r += self.bez_a[BEZ_AR] * f64::powf(x_, 3.0);
            input_sample_r = mid_r * under + (input_sample_r - mid_r) * over;
            if in_trim != 1.0 {
                input_sample_l *= in_trim;
                input_sample_r *= in_trim;
            }
            if f64::abs(self.iir_sample_al) < 1.18e-37 {
                self.iir_sample_al = 0.0;
            }
            self.iir_sample_al =
                self.iir_sample_al * (1.0 - iir_amount_a) + input_sample_l * iir_amount_a;
            input_sample_l -= self.iir_sample_al;
            if f64::abs(self.iir_sample_ar) < 1.18e-37 {
                self.iir_sample_ar = 0.0;
            }
            self.iir_sample_ar =
                self.iir_sample_ar * (1.0 - iir_amount_a) + input_sample_r * iir_amount_a;
            input_sample_r -= self.iir_sample_ar;
            let mut out_sample: f64 = self.biquad_e[2] * input_sample_l
                + self.biquad_e[3] * self.biquad_e[7]
                + self.biquad_e[4] * self.biquad_e[8]
                - self.biquad_e[5] * self.biquad_e[9]
                - self.biquad_e[6] * self.biquad_e[10];
            self.biquad_e[8] = self.biquad_e[7];
            self.biquad_e[7] = input_sample_l;
            input_sample_l = out_sample;
            self.biquad_e[10] = self.biquad_e[9];
            self.biquad_e[9] = input_sample_l;
            out_sample = self.biquad_e[2] * input_sample_r
                + self.biquad_e[3] * self.biquad_e[11]
                + self.biquad_e[4] * self.biquad_e[12]
                - self.biquad_e[5] * self.biquad_e[13]
                - self.biquad_e[6] * self.biquad_e[14];
            self.biquad_e[12] = self.biquad_e[11];
            self.biquad_e[11] = input_sample_r;
            input_sample_r = out_sample;
            self.biquad_e[14] = self.biquad_e[13];
            self.biquad_e[13] = input_sample_r;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_l -= input_sample_l
                * input_sample_l
                * input_sample_l
                * input_sample_l
                * input_sample_l
                * 0.1768;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            input_sample_r -= input_sample_r
                * input_sample_r
                * input_sample_r
                * input_sample_r
                * input_sample_r
                * 0.1768;
            out_sample = self.biquad_f[2] * input_sample_l
                + self.biquad_f[3] * self.biquad_f[7]
                + self.biquad_f[4] * self.biquad_f[8]
                - self.biquad_f[5] * self.biquad_f[9]
                - self.biquad_f[6] * self.biquad_f[10];
            self.biquad_f[8] = self.biquad_f[7];
            self.biquad_f[7] = input_sample_l;
            input_sample_l = out_sample;
            self.biquad_f[10] = self.biquad_f[9];
            self.biquad_f[9] = input_sample_l;
            out_sample = self.biquad_f[2] * input_sample_r
                + self.biquad_f[3] * self.biquad_f[11]
                + self.biquad_f[4] * self.biquad_f[12]
                - self.biquad_f[5] * self.biquad_f[13]
                - self.biquad_f[6] * self.biquad_f[14];
            self.biquad_f[12] = self.biquad_f[11];
            self.biquad_f[11] = input_sample_r;
            input_sample_r = out_sample;
            self.biquad_f[14] = self.biquad_f[13];
            self.biquad_f[13] = input_sample_r;
            if out_trim != 1.0 {
                input_sample_l *= out_trim;
                input_sample_r *= out_trim;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
