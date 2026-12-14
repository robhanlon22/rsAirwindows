//! ZRegion2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ZRegion2",
    "rszreh",
    &[
        Parameter::new("Input", 0.1),
        Parameter::new("First", 0.5),
        Parameter::new("Last", 0.5),
        Parameter::new("Poles", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

const BIQ_FREQ: usize = 0;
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
const FIX_FREQ: usize = 0;
const FIX_RESO: usize = 1;
const FIX_A0: usize = 2;
const FIX_A1: usize = 3;
const FIX_A2: usize = 4;
const FIX_B1: usize = 5;
const FIX_B2: usize = 6;
const FIX_S_L1: usize = 7;
const FIX_S_L2: usize = 8;
const FIX_S_R1: usize = 9;
const FIX_S_R2: usize = 10;
#[derive(Debug)]
struct State {
    iir_sample_al: f64,
    iir_sample_ar: f64,
    biquad: [f64; 21],
    biquad_a: [f64; 21],
    biquad_b: [f64; 21],
    biquad_c: [f64; 21],
    biquad_d: [f64; 21],
    in_trim_a: f64,
    in_trim_b: f64,
    wet_a: f64,
    wet_b: f64,
    overall_wet_a: f64,
    overall_wet_b: f64,
    fix_a: [f64; 11],
    fix_b: [f64; 11],
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            iir_sample_al: 0.0,
            iir_sample_ar: 0.0,
            biquad: [0.0; 21],
            biquad_a: [0.0; 21],
            biquad_b: [0.0; 21],
            biquad_c: [0.0; 21],
            biquad_d: [0.0; 21],
            in_trim_a: 0.1,
            in_trim_b: 0.1,
            wet_a: 0.5,
            wet_b: 0.5,
            overall_wet_a: 1.0,
            overall_wet_b: 1.0,
            fix_a: [0.0; 11],
            fix_b: [0.0; 11],
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_input, control_first, control_last, control_poles, control_dry_wet] = params;
        let mut sample_frames = left.len() as i32;
        let in_frames_to_process: i32 = sample_frames;
        let overallscale = crate::math::scale(sample_rate);
        let high = f64::from(control_first);
        let low = f64::from(control_last);
        let mid: f64 = (high + low) * 0.5;
        let spread: f64 = 1.001 - f64::abs(high - low);
        self.biquad[BIQ_FREQ] = f64::powf(high, 3.0) * 20000.0 / sample_rate;
        if self.biquad[BIQ_FREQ] < 9e-05 {
            self.biquad[BIQ_FREQ] = 9e-05;
        }
        let compensation = f64::sqrt(self.biquad[BIQ_FREQ]) * 6.4 * spread;
        let clip_factor: f64 = 0.75 + self.biquad[BIQ_FREQ] * f64::from(control_poles) * 37.0;
        self.biquad_a[BIQ_FREQ] = f64::powf((high + mid) * 0.5, 3.0) * 20000.0 / sample_rate;
        if self.biquad_a[BIQ_FREQ] < 9e-05 {
            self.biquad_a[BIQ_FREQ] = 9e-05;
        }
        let compensation_a = f64::sqrt(self.biquad_a[BIQ_FREQ]) * 6.4 * spread;
        let clip_factor_a: f64 = 0.75 + self.biquad_a[BIQ_FREQ] * f64::from(control_poles) * 37.0;
        self.biquad_b[BIQ_FREQ] = f64::powf(mid, 3.0) * 20000.0 / sample_rate;
        if self.biquad_b[BIQ_FREQ] < 9e-05 {
            self.biquad_b[BIQ_FREQ] = 9e-05;
        }
        let compensation_b = f64::sqrt(self.biquad_b[BIQ_FREQ]) * 6.4 * spread;
        let clip_factor_b: f64 = 0.75 + self.biquad_b[BIQ_FREQ] * f64::from(control_poles) * 37.0;
        self.biquad_c[BIQ_FREQ] = f64::powf((mid + low) * 0.5, 3.0) * 20000.0 / sample_rate;
        if self.biquad_c[BIQ_FREQ] < 9e-05 {
            self.biquad_c[BIQ_FREQ] = 9e-05;
        }
        let compensation_c = f64::sqrt(self.biquad_c[BIQ_FREQ]) * 6.4 * spread;
        let clip_factor_c: f64 = 0.75 + self.biquad_c[BIQ_FREQ] * f64::from(control_poles) * 37.0;
        self.biquad_d[BIQ_FREQ] = f64::powf(low, 3.0) * 20000.0 / sample_rate;
        if self.biquad_d[BIQ_FREQ] < 9e-05 {
            self.biquad_d[BIQ_FREQ] = 9e-05;
        }
        let compensation_d = f64::sqrt(self.biquad_d[BIQ_FREQ]) * 6.4 * spread;
        let clip_factor_d: f64 = 0.75 + self.biquad_d[BIQ_FREQ] * f64::from(control_poles) * 37.0;
        self.biquad[BIQ_A_A0] = self.biquad[BIQ_A_B0];
        self.biquad[BIQ_A_A1] = self.biquad[BIQ_A_B1];
        self.biquad[BIQ_A_A2] = self.biquad[BIQ_A_B2];
        self.biquad[BIQ_B_A1] = self.biquad[BIQ_B_B1];
        self.biquad[BIQ_B_A2] = self.biquad[BIQ_B_B2];
        self.biquad_a[BIQ_A_A0] = self.biquad_a[BIQ_A_B0];
        self.biquad_a[BIQ_A_A1] = self.biquad_a[BIQ_A_B1];
        self.biquad_a[BIQ_A_A2] = self.biquad_a[BIQ_A_B2];
        self.biquad_a[BIQ_B_A1] = self.biquad_a[BIQ_B_B1];
        self.biquad_a[BIQ_B_A2] = self.biquad_a[BIQ_B_B2];
        self.biquad_b[BIQ_A_A0] = self.biquad_b[BIQ_A_B0];
        self.biquad_b[BIQ_A_A1] = self.biquad_b[BIQ_A_B1];
        self.biquad_b[BIQ_A_A2] = self.biquad_b[BIQ_A_B2];
        self.biquad_b[BIQ_B_A1] = self.biquad_b[BIQ_B_B1];
        self.biquad_b[BIQ_B_A2] = self.biquad_b[BIQ_B_B2];
        self.biquad_c[BIQ_A_A0] = self.biquad_c[BIQ_A_B0];
        self.biquad_c[BIQ_A_A1] = self.biquad_c[BIQ_A_B1];
        self.biquad_c[BIQ_A_A2] = self.biquad_c[BIQ_A_B2];
        self.biquad_c[BIQ_B_A1] = self.biquad_c[BIQ_B_B1];
        self.biquad_c[BIQ_B_A2] = self.biquad_c[BIQ_B_B2];
        self.biquad_d[BIQ_A_A0] = self.biquad_d[BIQ_A_B0];
        self.biquad_d[BIQ_A_A1] = self.biquad_d[BIQ_A_B1];
        self.biquad_d[BIQ_A_A2] = self.biquad_d[BIQ_A_B2];
        self.biquad_d[BIQ_B_A1] = self.biquad_d[BIQ_B_B1];
        self.biquad_d[BIQ_B_A2] = self.biquad_d[BIQ_B_B2];
        let mut k = f64::tan(std::f64::consts::PI * self.biquad[BIQ_FREQ]);
        let mut norm: f64 = 1.0 / (1.0 + k / 0.7071 + k * k);
        self.biquad[BIQ_A_B0] = k / 0.7071 * norm;
        self.biquad[BIQ_A_B2] = -self.biquad[BIQ_A_B0];
        self.biquad[BIQ_B_B1] = 2.0 * (k * k - 1.0) * norm;
        self.biquad[BIQ_B_B2] = (1.0 - k / 0.7071 + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.biquad_a[BIQ_FREQ]);
        norm = 1.0 / (1.0 + k / 0.7071 + k * k);
        self.biquad_a[BIQ_A_B0] = k / 0.7071 * norm;
        self.biquad_a[BIQ_A_B2] = -self.biquad_a[BIQ_A_B0];
        self.biquad_a[BIQ_B_B1] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_a[BIQ_B_B2] = (1.0 - k / 0.7071 + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.biquad_b[BIQ_FREQ]);
        norm = 1.0 / (1.0 + k / 0.7071 + k * k);
        self.biquad_b[BIQ_A_B0] = k / 0.7071 * norm;
        self.biquad_b[BIQ_A_B2] = -self.biquad_b[BIQ_A_B0];
        self.biquad_b[BIQ_B_B1] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_b[BIQ_B_B2] = (1.0 - k / 0.7071 + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.biquad_c[BIQ_FREQ]);
        norm = 1.0 / (1.0 + k / 0.7071 + k * k);
        self.biquad_c[BIQ_A_B0] = k / 0.7071 * norm;
        self.biquad_c[BIQ_A_B2] = -self.biquad_c[BIQ_A_B0];
        self.biquad_c[BIQ_B_B1] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_c[BIQ_B_B2] = (1.0 - k / 0.7071 + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.biquad_d[BIQ_FREQ]);
        norm = 1.0 / (1.0 + k / 0.7071 + k * k);
        self.biquad_d[BIQ_A_B0] = k / 0.7071 * norm;
        self.biquad_d[BIQ_A_B2] = -self.biquad_d[BIQ_A_B0];
        self.biquad_d[BIQ_B_B1] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_d[BIQ_B_B2] = (1.0 - k / 0.7071 + k * k) * norm;
        self.in_trim_a = self.in_trim_b;
        self.in_trim_b = f64::from(control_input) * 10.0;
        self.in_trim_b *= self.in_trim_b;
        self.in_trim_b *= self.in_trim_b;
        self.wet_a = self.wet_b;
        self.wet_b = f64::from(control_poles);
        self.overall_wet_a = self.overall_wet_b;
        self.overall_wet_b = f64::from(control_dry_wet);
        let iir_amount_a: f64 = 0.00069 / overallscale;
        self.fix_b[FIX_FREQ] = {
            self.fix_a[FIX_FREQ] = 15500.0 / sample_rate;
            self.fix_a[FIX_FREQ]
        };
        self.fix_b[FIX_RESO] = {
            self.fix_a[FIX_RESO] = 0.935;
            self.fix_a[FIX_RESO]
        };
        k = f64::tan(std::f64::consts::PI * self.fix_a[FIX_FREQ]);
        norm = 1.0 / (1.0 + k / self.fix_a[FIX_RESO] + k * k);
        self.fix_a[FIX_A0] = k * k * norm;
        self.fix_a[FIX_A1] = 2.0 * self.fix_a[FIX_A0];
        self.fix_a[FIX_A2] = self.fix_a[FIX_A0];
        self.fix_a[FIX_B1] = 2.0 * (k * k - 1.0) * norm;
        self.fix_a[FIX_B2] = (1.0 - k / self.fix_a[FIX_RESO] + k * k) * norm;
        for x in 0i32..7 {
            self.fix_b[x as usize] = self.fix_a[x as usize];
        }
        let mut out_sample: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            sample_frames -= 1;
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let overall_dry_sample_l: f64 = input_sample_l;
            let overall_dry_sample_r: f64 = input_sample_r;
            let mut nuke_level_l: f64;
            let mut nuke_level_r: f64;
            let temp: f64 = f64::from(sample_frames) / f64::from(in_frames_to_process);
            self.biquad[BIQ_A0] =
                self.biquad[BIQ_A_A0] * temp + self.biquad[BIQ_A_B0] * (1.0 - temp);
            self.biquad[BIQ_A1] =
                self.biquad[BIQ_A_A1] * temp + self.biquad[BIQ_A_B1] * (1.0 - temp);
            self.biquad[BIQ_A2] =
                self.biquad[BIQ_A_A2] * temp + self.biquad[BIQ_A_B2] * (1.0 - temp);
            self.biquad[BIQ_B1] =
                self.biquad[BIQ_B_A1] * temp + self.biquad[BIQ_B_B1] * (1.0 - temp);
            self.biquad[BIQ_B2] =
                self.biquad[BIQ_B_A2] * temp + self.biquad[BIQ_B_B2] * (1.0 - temp);
            self.biquad_a[BIQ_A0] =
                self.biquad_a[BIQ_A_A0] * temp + self.biquad_a[BIQ_A_B0] * (1.0 - temp);
            self.biquad_a[BIQ_A1] =
                self.biquad_a[BIQ_A_A1] * temp + self.biquad_a[BIQ_A_B1] * (1.0 - temp);
            self.biquad_a[BIQ_A2] =
                self.biquad_a[BIQ_A_A2] * temp + self.biquad_a[BIQ_A_B2] * (1.0 - temp);
            self.biquad_a[BIQ_B1] =
                self.biquad_a[BIQ_B_A1] * temp + self.biquad_a[BIQ_B_B1] * (1.0 - temp);
            self.biquad_a[BIQ_B2] =
                self.biquad_a[BIQ_B_A2] * temp + self.biquad_a[BIQ_B_B2] * (1.0 - temp);
            self.biquad_b[BIQ_A0] =
                self.biquad_b[BIQ_A_A0] * temp + self.biquad_b[BIQ_A_B0] * (1.0 - temp);
            self.biquad_b[BIQ_A1] =
                self.biquad_b[BIQ_A_A1] * temp + self.biquad_b[BIQ_A_B1] * (1.0 - temp);
            self.biquad_b[BIQ_A2] =
                self.biquad_b[BIQ_A_A2] * temp + self.biquad_b[BIQ_A_B2] * (1.0 - temp);
            self.biquad_b[BIQ_B1] =
                self.biquad_b[BIQ_B_A1] * temp + self.biquad_b[BIQ_B_B1] * (1.0 - temp);
            self.biquad_b[BIQ_B2] =
                self.biquad_b[BIQ_B_A2] * temp + self.biquad_b[BIQ_B_B2] * (1.0 - temp);
            self.biquad_c[BIQ_A0] =
                self.biquad_c[BIQ_A_A0] * temp + self.biquad_c[BIQ_A_B0] * (1.0 - temp);
            self.biquad_c[BIQ_A1] =
                self.biquad_c[BIQ_A_A1] * temp + self.biquad_c[BIQ_A_B1] * (1.0 - temp);
            self.biquad_c[BIQ_A2] =
                self.biquad_c[BIQ_A_A2] * temp + self.biquad_c[BIQ_A_B2] * (1.0 - temp);
            self.biquad_c[BIQ_B1] =
                self.biquad_c[BIQ_B_A1] * temp + self.biquad_c[BIQ_B_B1] * (1.0 - temp);
            self.biquad_c[BIQ_B2] =
                self.biquad_c[BIQ_B_A2] * temp + self.biquad_c[BIQ_B_B2] * (1.0 - temp);
            self.biquad_d[BIQ_A0] =
                self.biquad_d[BIQ_A_A0] * temp + self.biquad_d[BIQ_A_B0] * (1.0 - temp);
            self.biquad_d[BIQ_A1] =
                self.biquad_d[BIQ_A_A1] * temp + self.biquad_d[BIQ_A_B1] * (1.0 - temp);
            self.biquad_d[BIQ_A2] =
                self.biquad_d[BIQ_A_A2] * temp + self.biquad_d[BIQ_A_B2] * (1.0 - temp);
            self.biquad_d[BIQ_B1] =
                self.biquad_d[BIQ_B_A1] * temp + self.biquad_d[BIQ_B_B1] * (1.0 - temp);
            self.biquad_d[BIQ_B2] =
                self.biquad_d[BIQ_B_A2] * temp + self.biquad_d[BIQ_B_B2] * (1.0 - temp);
            let in_trim: f64 = self.in_trim_a * temp + self.in_trim_b * (1.0 - temp);
            let wet: f64 = self.wet_a * temp + self.wet_b * (1.0 - temp);
            let [a_wet, b_wet, c_wet, d_wet] = crate::math::stage_mix(wet);
            let overall_wet: f64 = self.overall_wet_a * temp + self.overall_wet_b * (1.0 - temp);
            if in_trim != 1.0 {
                input_sample_l *= in_trim;
                input_sample_r *= in_trim;
            }
            input_sample_l *= clip_factor;
            input_sample_l = input_sample_l.clamp(-1.57079633, 1.57079633);
            input_sample_l = f64::sin(input_sample_l);
            out_sample = input_sample_l * self.biquad[BIQ_A0] + self.biquad[BIQ_S_L1];
            self.biquad[BIQ_S_L1] = input_sample_l * self.biquad[BIQ_A1]
                - out_sample * self.biquad[BIQ_B1]
                + self.biquad[BIQ_S_L2];
            self.biquad[BIQ_S_L2] =
                input_sample_l * self.biquad[BIQ_A2] - out_sample * self.biquad[BIQ_B2];
            input_sample_l = out_sample / compensation;
            nuke_level_l = input_sample_l;
            input_sample_r *= clip_factor;
            input_sample_r = input_sample_r.clamp(-1.57079633, 1.57079633);
            input_sample_r = f64::sin(input_sample_r);
            out_sample = input_sample_r * self.biquad[BIQ_A0] + self.biquad[BIQ_S_R1];
            self.biquad[BIQ_S_R1] = input_sample_r * self.biquad[BIQ_A1]
                - out_sample * self.biquad[BIQ_B1]
                + self.biquad[BIQ_S_R2];
            self.biquad[BIQ_S_R2] =
                input_sample_r * self.biquad[BIQ_A2] - out_sample * self.biquad[BIQ_B2];
            input_sample_r = out_sample / compensation;
            nuke_level_r = input_sample_r;
            if a_wet > 0.0 {
                input_sample_l *= clip_factor_a;
                input_sample_l = input_sample_l.clamp(-1.57079633, 1.57079633);
                input_sample_l = f64::sin(input_sample_l);
                out_sample = input_sample_l * self.biquad_a[BIQ_A0] + self.biquad_a[BIQ_S_L1];
                self.biquad_a[BIQ_S_L1] = input_sample_l * self.biquad_a[BIQ_A1]
                    - out_sample * self.biquad_a[BIQ_B1]
                    + self.biquad_a[BIQ_S_L2];
                self.biquad_a[BIQ_S_L2] =
                    input_sample_l * self.biquad_a[BIQ_A2] - out_sample * self.biquad_a[BIQ_B2];
                input_sample_l = out_sample / compensation_a;
                input_sample_l = input_sample_l * a_wet + nuke_level_l * (1.0 - a_wet);
                nuke_level_l = input_sample_l;
                input_sample_r *= clip_factor_a;
                input_sample_r = input_sample_r.clamp(-1.57079633, 1.57079633);
                input_sample_r = f64::sin(input_sample_r);
                out_sample = input_sample_r * self.biquad_a[BIQ_A0] + self.biquad_a[BIQ_S_R1];
                self.biquad_a[BIQ_S_R1] = input_sample_r * self.biquad_a[BIQ_A1]
                    - out_sample * self.biquad_a[BIQ_B1]
                    + self.biquad_a[BIQ_S_R2];
                self.biquad_a[BIQ_S_R2] =
                    input_sample_r * self.biquad_a[BIQ_A2] - out_sample * self.biquad_a[BIQ_B2];
                input_sample_r = out_sample / compensation_a;
                input_sample_r = input_sample_r * a_wet + nuke_level_r * (1.0 - a_wet);
                nuke_level_r = input_sample_r;
            }
            if b_wet > 0.0 {
                input_sample_l *= clip_factor_b;
                input_sample_l = input_sample_l.clamp(-1.57079633, 1.57079633);
                input_sample_l = f64::sin(input_sample_l);
                out_sample = input_sample_l * self.biquad_b[BIQ_A0] + self.biquad_b[BIQ_S_L1];
                self.biquad_b[BIQ_S_L1] = input_sample_l * self.biquad_b[BIQ_A1]
                    - out_sample * self.biquad_b[BIQ_B1]
                    + self.biquad_b[BIQ_S_L2];
                self.biquad_b[BIQ_S_L2] =
                    input_sample_l * self.biquad_b[BIQ_A2] - out_sample * self.biquad_b[BIQ_B2];
                input_sample_l = out_sample / compensation_b;
                input_sample_l = input_sample_l * b_wet + nuke_level_l * (1.0 - b_wet);
                nuke_level_l = input_sample_l;
                input_sample_r *= clip_factor_b;
                input_sample_r = input_sample_r.clamp(-1.57079633, 1.57079633);
                input_sample_r = f64::sin(input_sample_r);
                out_sample = input_sample_r * self.biquad_b[BIQ_A0] + self.biquad_b[BIQ_S_R1];
                self.biquad_b[BIQ_S_R1] = input_sample_r * self.biquad_b[BIQ_A1]
                    - out_sample * self.biquad_b[BIQ_B1]
                    + self.biquad_b[BIQ_S_R2];
                self.biquad_b[BIQ_S_R2] =
                    input_sample_r * self.biquad_b[BIQ_A2] - out_sample * self.biquad_b[BIQ_B2];
                input_sample_r = out_sample / compensation_b;
                input_sample_r = input_sample_r * b_wet + nuke_level_r * (1.0 - b_wet);
                nuke_level_r = input_sample_r;
            }
            if c_wet > 0.0 {
                input_sample_l *= clip_factor_c;
                input_sample_l = input_sample_l.clamp(-1.57079633, 1.57079633);
                input_sample_l = f64::sin(input_sample_l);
                out_sample = input_sample_l * self.biquad_c[BIQ_A0] + self.biquad_c[BIQ_S_L1];
                self.biquad_c[BIQ_S_L1] = input_sample_l * self.biquad_c[BIQ_A1]
                    - out_sample * self.biquad_c[BIQ_B1]
                    + self.biquad_c[BIQ_S_L2];
                self.biquad_c[BIQ_S_L2] =
                    input_sample_l * self.biquad_c[BIQ_A2] - out_sample * self.biquad_c[BIQ_B2];
                input_sample_l = out_sample / compensation_c;
                input_sample_l = input_sample_l * c_wet + nuke_level_l * (1.0 - c_wet);
                nuke_level_l = input_sample_l;
                input_sample_r *= clip_factor_c;
                input_sample_r = input_sample_r.clamp(-1.57079633, 1.57079633);
                input_sample_r = f64::sin(input_sample_r);
                out_sample = input_sample_r * self.biquad_c[BIQ_A0] + self.biquad_c[BIQ_S_R1];
                self.biquad_c[BIQ_S_R1] = input_sample_r * self.biquad_c[BIQ_A1]
                    - out_sample * self.biquad_c[BIQ_B1]
                    + self.biquad_c[BIQ_S_R2];
                self.biquad_c[BIQ_S_R2] =
                    input_sample_r * self.biquad_c[BIQ_A2] - out_sample * self.biquad_c[BIQ_B2];
                input_sample_r = out_sample / compensation_c;
                input_sample_r = input_sample_r * c_wet + nuke_level_r * (1.0 - c_wet);
                nuke_level_r = input_sample_r;
            }
            if d_wet > 0.0 {
                input_sample_l *= clip_factor_d;
                input_sample_l = input_sample_l.clamp(-1.57079633, 1.57079633);
                input_sample_l = f64::sin(input_sample_l);
                out_sample = input_sample_l * self.biquad_d[BIQ_A0] + self.biquad_d[BIQ_S_L1];
                self.biquad_d[BIQ_S_L1] = input_sample_l * self.biquad_d[BIQ_A1]
                    - out_sample * self.biquad_d[BIQ_B1]
                    + self.biquad_d[BIQ_S_L2];
                self.biquad_d[BIQ_S_L2] =
                    input_sample_l * self.biquad_d[BIQ_A2] - out_sample * self.biquad_d[BIQ_B2];
                input_sample_l = out_sample / compensation_d;
                input_sample_l = input_sample_l * d_wet + nuke_level_l * (1.0 - d_wet);
                input_sample_r *= clip_factor_d;
                input_sample_r = input_sample_r.clamp(-1.57079633, 1.57079633);
                input_sample_r = f64::sin(input_sample_r);
                out_sample = input_sample_r * self.biquad_d[BIQ_A0] + self.biquad_d[BIQ_S_R1];
                self.biquad_d[BIQ_S_R1] = input_sample_r * self.biquad_d[BIQ_A1]
                    - out_sample * self.biquad_d[BIQ_B1]
                    + self.biquad_d[BIQ_S_R2];
                self.biquad_d[BIQ_S_R2] =
                    input_sample_r * self.biquad_d[BIQ_A2] - out_sample * self.biquad_d[BIQ_B2];
                input_sample_r = out_sample / compensation_d;
                input_sample_r = input_sample_r * d_wet + nuke_level_r * (1.0 - d_wet);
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
            out_sample = input_sample_l * self.fix_a[FIX_A0] + self.fix_a[FIX_S_L1];
            self.fix_a[FIX_S_L1] = input_sample_l * self.fix_a[FIX_A1]
                - out_sample * self.fix_a[FIX_B1]
                + self.fix_a[FIX_S_L2];
            self.fix_a[FIX_S_L2] =
                input_sample_l * self.fix_a[FIX_A2] - out_sample * self.fix_a[FIX_B2];
            input_sample_l = out_sample;
            out_sample = input_sample_r * self.fix_a[FIX_A0] + self.fix_a[FIX_S_R1];
            self.fix_a[FIX_S_R1] = input_sample_r * self.fix_a[FIX_A1]
                - out_sample * self.fix_a[FIX_B1]
                + self.fix_a[FIX_S_R2];
            self.fix_a[FIX_S_R2] =
                input_sample_r * self.fix_a[FIX_A2] - out_sample * self.fix_a[FIX_B2];
            input_sample_r = out_sample;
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
            out_sample = input_sample_l * self.fix_b[FIX_A0] + self.fix_b[FIX_S_L1];
            self.fix_b[FIX_S_L1] = input_sample_l * self.fix_b[FIX_A1]
                - out_sample * self.fix_b[FIX_B1]
                + self.fix_b[FIX_S_L2];
            self.fix_b[FIX_S_L2] =
                input_sample_l * self.fix_b[FIX_A2] - out_sample * self.fix_b[FIX_B2];
            input_sample_l = out_sample;
            out_sample = input_sample_r * self.fix_b[FIX_A0] + self.fix_b[FIX_S_R1];
            self.fix_b[FIX_S_R1] = input_sample_r * self.fix_b[FIX_A1]
                - out_sample * self.fix_b[FIX_B1]
                + self.fix_b[FIX_S_R2];
            self.fix_b[FIX_S_R2] =
                input_sample_r * self.fix_b[FIX_A2] - out_sample * self.fix_b[FIX_B2];
            input_sample_r = out_sample;
            if overall_wet != 1.0 {
                input_sample_l =
                    input_sample_l * overall_wet + overall_dry_sample_l * (1.0 - overall_wet);
                input_sample_r =
                    input_sample_r * overall_wet + overall_dry_sample_r * (1.0 - overall_wet);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
