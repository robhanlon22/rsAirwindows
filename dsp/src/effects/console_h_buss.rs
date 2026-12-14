//! ConsoleHBuss · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ConsoleHBuss",
    "rschpb",
    &[
        Parameter::new("High", 0.5).unit("eq"),
        Parameter::new("Mid", 0.5),
        Parameter::new("Low", 0.5),
        Parameter::new("Thresh", 1.0).unit("dyn"),
        Parameter::new("Lowpass", 1.0).unit("fltr"),
        Parameter::new("Hipass", 0.0),
        Parameter::new("Pan", 0.5),
        Parameter::new("Fader", 0.5),
    ],
);

const BIQ_FREQ: usize = 0;
const BIQ_A0: usize = 2;
const BIQ_A1: usize = 3;
const BIQ_A2: usize = 4;
const BIQ_B1: usize = 5;
const BIQ_B2: usize = 6;
const BIQ_S_L1: usize = 7;
const BIQ_S_L2: usize = 8;
const BIQ_S_R1: usize = 9;
const BIQ_S_R2: usize = 10;
const BEZ_A: usize = 0;
const BEZ_B: usize = 1;
const BEZ_C: usize = 2;
const BEZ_CTRL: usize = 3;
const BEZ_CYCLE: usize = 4;
const HILP_FREQ: usize = 0;
const HILP_TEMP: usize = 1;
const HILP_A0: usize = 2;
const HILP_A_A0: usize = 3;
const HILP_A_B0: usize = 4;
const HILP_A1: usize = 5;
const HILP_A_A1: usize = 6;
const HILP_A_B1: usize = 7;
const HILP_B1: usize = 8;
const HILP_B_A1: usize = 9;
const HILP_B_B1: usize = 10;
const HILP_B2: usize = 11;
const HILP_B_A2: usize = 12;
const HILP_B_B2: usize = 13;
const HILP_C0: usize = 14;
const HILP_C_A0: usize = 15;
const HILP_C_B0: usize = 16;
const HILP_C1: usize = 17;
const HILP_C_A1: usize = 18;
const HILP_C_B1: usize = 19;
const HILP_D1: usize = 20;
const HILP_D_A1: usize = 21;
const HILP_D_B1: usize = 22;
const HILP_D2: usize = 23;
const HILP_D_A2: usize = 24;
const HILP_D_B2: usize = 25;
const HILP_E0: usize = 26;
const HILP_E_A0: usize = 27;
const HILP_E_B0: usize = 28;
const HILP_E1: usize = 29;
const HILP_E_A1: usize = 30;
const HILP_E_B1: usize = 31;
const HILP_F1: usize = 32;
const HILP_F_A1: usize = 33;
const HILP_F_B1: usize = 34;
const HILP_F2: usize = 35;
const HILP_F_A2: usize = 36;
const HILP_F_B2: usize = 37;
const HILP_A_L1: usize = 38;
const HILP_A_L2: usize = 39;
const HILP_A_R1: usize = 40;
const HILP_A_R2: usize = 41;
const HILP_C_L1: usize = 42;
const HILP_C_L2: usize = 43;
const HILP_C_R1: usize = 44;
const HILP_C_R2: usize = 45;
const HILP_E_L1: usize = 46;
const HILP_E_L2: usize = 47;
const HILP_E_R1: usize = 48;
const HILP_E_R2: usize = 49;
#[derive(Debug)]
struct State {
    high_fast: [f64; 11],
    low_fast: [f64; 11],
    high_fast_liir: f64,
    high_fast_riir: f64,
    low_fast_liir: f64,
    low_fast_riir: f64,
    bez_comp_f: [f64; 5],
    bez_comp_s: [f64; 5],
    highpass: [f64; 50],
    lowpass: [f64; 50],
    pan_a: f64,
    pan_b: f64,
    in_trim_a: f64,
    in_trim_b: f64,
    avg32_l: [f64; 33],
    avg32_r: [f64; 33],
    avg16_l: [f64; 17],
    avg16_r: [f64; 17],
    avg8_l: [f64; 9],
    avg8_r: [f64; 9],
    avg4_l: [f64; 5],
    avg4_r: [f64; 5],
    avg2_l: [f64; 3],
    avg2_r: [f64; 3],
    avg_pos: i32,
    last_slew_l: f64,
    last_slew_r: f64,
    last_slewple_l: f64,
    last_slewple_r: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            high_fast: [0.0; 11],
            low_fast: [0.0; 11],
            high_fast_liir: 0.0,
            high_fast_riir: 0.0,
            low_fast_liir: 0.0,
            low_fast_riir: 0.0,
            bez_comp_f: [0.0; 5],
            bez_comp_s: [0.0; 5],
            highpass: [0.0; 50],
            lowpass: [0.0; 50],
            pan_a: 0.5,
            pan_b: 0.5,
            in_trim_a: 0.5,
            in_trim_b: 0.5,
            avg32_l: [0.0; 33],
            avg32_r: [0.0; 33],
            avg16_l: [0.0; 17],
            avg16_r: [0.0; 17],
            avg8_l: [0.0; 9],
            avg8_r: [0.0; 9],
            avg4_l: [0.0; 5],
            avg4_r: [0.0; 5],
            avg2_l: [0.0; 3],
            avg2_r: [0.0; 3],
            avg_pos: 0,
            last_slew_l: 0.0,
            last_slew_r: 0.0,
            last_slewple_l: 0.0,
            last_slewple_r: 0.0,
            noise: crate::noise::Stereo::default(),
        };
        state.bez_comp_f[BEZ_CYCLE] = 1.0;
        state.bez_comp_s[BEZ_CYCLE] = 1.0;
        state
    }
}

impl Kernel<8> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 8],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_high, control_mid, control_low, control_thresh, control_lowpass, control_hipass, control_pan, control_fader] =
            params;
        let mut sample_frames = left.len() as i32;
        let in_frames_to_process: i32 = sample_frames;
        let overallscale = crate::math::scale(sample_rate);
        let mut spacing: i32 = f64::floor(overallscale * 2.0) as i32;
        spacing = spacing.clamp(2, 32);
        let mut treble_gain = (f64::from(control_high) - 0.5) * 2.0;
        treble_gain = 1.0 + treble_gain * f64::abs(treble_gain) * f64::abs(treble_gain);
        let mut mid_gain = (f64::from(control_mid) - 0.5) * 2.0;
        mid_gain = 1.0 + mid_gain * f64::abs(mid_gain) * f64::abs(mid_gain);
        let mut bass_gain = (f64::from(control_low) - 0.5) * 2.0;
        bass_gain = 1.0 + bass_gain * f64::abs(bass_gain) * f64::abs(bass_gain);
        let mut high_coef: f64 = 0.0;
        let mut low_coef: f64 = 0.0;
        let mut omega: f64;
        let mut biq_k: f64;
        let mut norm: f64;
        let eq_off: bool = treble_gain == 1.0 && mid_gain == 1.0 && bass_gain == 1.0;
        if !eq_off {
            self.high_fast[BIQ_FREQ] = 4000.0 / sample_rate;
            omega = 2.0 * std::f64::consts::PI * (4000.0 / sample_rate);
            biq_k = 2.0 - f64::cos(omega);
            high_coef = -f64::sqrt(biq_k * biq_k - 1.0) + biq_k;
            self.low_fast[BIQ_FREQ] = 200.0 / sample_rate;
            omega = 2.0 * std::f64::consts::PI * (200.0 / sample_rate);
            biq_k = 2.0 - f64::cos(omega);
            low_coef = -f64::sqrt(biq_k * biq_k - 1.0) + biq_k;
            biq_k = f64::tan(std::f64::consts::PI * self.high_fast[BIQ_FREQ]);
            norm = 1.0 / (1.0 + biq_k + biq_k * biq_k);
            self.high_fast[BIQ_A0] = biq_k * biq_k * norm;
            self.high_fast[BIQ_A1] = 2.0 * self.high_fast[BIQ_A0];
            self.high_fast[BIQ_A2] = self.high_fast[BIQ_A0];
            self.high_fast[BIQ_B1] = 2.0 * (biq_k * biq_k - 1.0) * norm;
            self.high_fast[BIQ_B2] = (1.0 - biq_k + biq_k * biq_k) * norm;
            biq_k = f64::tan(std::f64::consts::PI * self.low_fast[BIQ_FREQ]);
            norm = 1.0 / (1.0 + biq_k + biq_k * biq_k);
            self.low_fast[BIQ_A0] = biq_k * biq_k * norm;
            self.low_fast[BIQ_A1] = 2.0 * self.low_fast[BIQ_A0];
            self.low_fast[BIQ_A2] = self.low_fast[BIQ_A0];
            self.low_fast[BIQ_B1] = 2.0 * (biq_k * biq_k - 1.0) * norm;
            self.low_fast[BIQ_B2] = (1.0 - biq_k + biq_k * biq_k) * norm;
        }
        let bez_c_thresh = f64::powf(1.0 - f64::from(control_thresh), 6.0) * 8.0;
        let mut bez_rez: f64 =
            f64::powf(1.0 - f64::from(control_thresh), 12.360679774997898) / overallscale;
        let mut slo_rez = f64::powf(1.0 - f64::from(control_thresh), 10.0) / overallscale;
        slo_rez = slo_rez.clamp(1e-05, 1.0);
        bez_rez = bez_rez.clamp(1e-05, 1.0);
        self.highpass[HILP_FREQ] =
            (f64::powf(f64::from(control_hipass), 3.0) * 24000.0 + 10.0) / sample_rate;
        if self.highpass[HILP_FREQ] > 0.495 {
            self.highpass[HILP_FREQ] = 0.495;
        }
        let mut highpass_engage: bool = true;
        if f64::from(control_hipass) == 0.0 {
            highpass_engage = false;
        }
        self.lowpass[HILP_FREQ] =
            (f64::powf(f64::from(control_lowpass), 3.0) * 24000.0 + 10.0) / sample_rate;
        if self.lowpass[HILP_FREQ] > 0.495 {
            self.lowpass[HILP_FREQ] = 0.495;
        }
        let mut lowpass_engage: bool = true;
        if f64::from(control_lowpass) == 1.0 {
            lowpass_engage = false;
        }
        self.highpass[HILP_A_A0] = self.highpass[HILP_A_B0];
        self.highpass[HILP_A_A1] = self.highpass[HILP_A_B1];
        self.highpass[HILP_B_A1] = self.highpass[HILP_B_B1];
        self.highpass[HILP_B_A2] = self.highpass[HILP_B_B2];
        self.highpass[HILP_C_A0] = self.highpass[HILP_C_B0];
        self.highpass[HILP_C_A1] = self.highpass[HILP_C_B1];
        self.highpass[HILP_D_A1] = self.highpass[HILP_D_B1];
        self.highpass[HILP_D_A2] = self.highpass[HILP_D_B2];
        self.highpass[HILP_E_A0] = self.highpass[HILP_E_B0];
        self.highpass[HILP_E_A1] = self.highpass[HILP_E_B1];
        self.highpass[HILP_F_A1] = self.highpass[HILP_F_B1];
        self.highpass[HILP_F_A2] = self.highpass[HILP_F_B2];
        self.lowpass[HILP_A_A0] = self.lowpass[HILP_A_B0];
        self.lowpass[HILP_A_A1] = self.lowpass[HILP_A_B1];
        self.lowpass[HILP_B_A1] = self.lowpass[HILP_B_B1];
        self.lowpass[HILP_B_A2] = self.lowpass[HILP_B_B2];
        self.lowpass[HILP_C_A0] = self.lowpass[HILP_C_B0];
        self.lowpass[HILP_C_A1] = self.lowpass[HILP_C_B1];
        self.lowpass[HILP_D_A1] = self.lowpass[HILP_D_B1];
        self.lowpass[HILP_D_A2] = self.lowpass[HILP_D_B2];
        self.lowpass[HILP_E_A0] = self.lowpass[HILP_E_B0];
        self.lowpass[HILP_E_A1] = self.lowpass[HILP_E_B1];
        self.lowpass[HILP_F_A1] = self.lowpass[HILP_F_B1];
        self.lowpass[HILP_F_A2] = self.lowpass[HILP_F_B2];
        biq_k = f64::tan(std::f64::consts::PI * self.highpass[HILP_FREQ]);
        norm = 1.0 / (1.0 + biq_k / 1.93185165 + biq_k * biq_k);
        self.highpass[HILP_A_B0] = norm;
        self.highpass[HILP_A_B1] = -2.0 * self.highpass[HILP_A_B0];
        self.highpass[HILP_B_B1] = 2.0 * (biq_k * biq_k - 1.0) * norm;
        self.highpass[HILP_B_B2] = (1.0 - biq_k / 1.93185165 + biq_k * biq_k) * norm;
        norm = 1.0 / (1.0 + biq_k / 0.70710678 + biq_k * biq_k);
        self.highpass[HILP_C_B0] = norm;
        self.highpass[HILP_C_B1] = -2.0 * self.highpass[HILP_C_B0];
        self.highpass[HILP_D_B1] = 2.0 * (biq_k * biq_k - 1.0) * norm;
        self.highpass[HILP_D_B2] = (1.0 - biq_k / 0.70710678 + biq_k * biq_k) * norm;
        norm = 1.0 / (1.0 + biq_k / 0.51763809 + biq_k * biq_k);
        self.highpass[HILP_E_B0] = norm;
        self.highpass[HILP_E_B1] = -2.0 * self.highpass[HILP_E_B0];
        self.highpass[HILP_F_B1] = 2.0 * (biq_k * biq_k - 1.0) * norm;
        self.highpass[HILP_F_B2] = (1.0 - biq_k / 0.51763809 + biq_k * biq_k) * norm;
        biq_k = f64::tan(std::f64::consts::PI * self.lowpass[HILP_FREQ]);
        norm = 1.0 / (1.0 + biq_k / 1.93185165 + biq_k * biq_k);
        self.lowpass[HILP_A_B0] = biq_k * biq_k * norm;
        self.lowpass[HILP_A_B1] = 2.0 * self.lowpass[HILP_A_B0];
        self.lowpass[HILP_B_B1] = 2.0 * (biq_k * biq_k - 1.0) * norm;
        self.lowpass[HILP_B_B2] = (1.0 - biq_k / 1.93185165 + biq_k * biq_k) * norm;
        norm = 1.0 / (1.0 + biq_k / 0.70710678 + biq_k * biq_k);
        self.lowpass[HILP_C_B0] = biq_k * biq_k * norm;
        self.lowpass[HILP_C_B1] = 2.0 * self.lowpass[HILP_C_B0];
        self.lowpass[HILP_D_B1] = 2.0 * (biq_k * biq_k - 1.0) * norm;
        self.lowpass[HILP_D_B2] = (1.0 - biq_k / 0.70710678 + biq_k * biq_k) * norm;
        norm = 1.0 / (1.0 + biq_k / 0.51763809 + biq_k * biq_k);
        self.lowpass[HILP_E_B0] = biq_k * biq_k * norm;
        self.lowpass[HILP_E_B1] = 2.0 * self.lowpass[HILP_E_B0];
        self.lowpass[HILP_F_B1] = 2.0 * (biq_k * biq_k - 1.0) * norm;
        self.lowpass[HILP_F_B2] = (1.0 - biq_k / 0.51763809 + biq_k * biq_k) * norm;
        if self.highpass[HILP_A_A0] == 0.0 {
            self.highpass[HILP_A_A0] = self.highpass[HILP_A_B0];
            self.highpass[HILP_A_A1] = self.highpass[HILP_A_B1];
            self.highpass[HILP_B_A1] = self.highpass[HILP_B_B1];
            self.highpass[HILP_B_A2] = self.highpass[HILP_B_B2];
            self.highpass[HILP_C_A0] = self.highpass[HILP_C_B0];
            self.highpass[HILP_C_A1] = self.highpass[HILP_C_B1];
            self.highpass[HILP_D_A1] = self.highpass[HILP_D_B1];
            self.highpass[HILP_D_A2] = self.highpass[HILP_D_B2];
            self.highpass[HILP_E_A0] = self.highpass[HILP_E_B0];
            self.highpass[HILP_E_A1] = self.highpass[HILP_E_B1];
            self.highpass[HILP_F_A1] = self.highpass[HILP_F_B1];
            self.highpass[HILP_F_A2] = self.highpass[HILP_F_B2];
            self.lowpass[HILP_A_A0] = self.lowpass[HILP_A_B0];
            self.lowpass[HILP_A_A1] = self.lowpass[HILP_A_B1];
            self.lowpass[HILP_B_A1] = self.lowpass[HILP_B_B1];
            self.lowpass[HILP_B_A2] = self.lowpass[HILP_B_B2];
            self.lowpass[HILP_C_A0] = self.lowpass[HILP_C_B0];
            self.lowpass[HILP_C_A1] = self.lowpass[HILP_C_B1];
            self.lowpass[HILP_D_A1] = self.lowpass[HILP_D_B1];
            self.lowpass[HILP_D_A2] = self.lowpass[HILP_D_B2];
            self.lowpass[HILP_E_A0] = self.lowpass[HILP_E_B0];
            self.lowpass[HILP_E_A1] = self.lowpass[HILP_E_B1];
            self.lowpass[HILP_F_A1] = self.lowpass[HILP_F_B1];
            self.lowpass[HILP_F_A2] = self.lowpass[HILP_F_B2];
        }
        self.pan_a = self.pan_b;
        self.pan_b = f64::from(control_pan) * 1.57079633;
        self.in_trim_a = self.in_trim_b;
        self.in_trim_b = f64::from(control_fader) * 2.0;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            sample_frames -= 1;
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let temp: f64 = f64::from(sample_frames) / f64::from(in_frames_to_process);
            self.highpass[HILP_A0] =
                self.highpass[HILP_A_A0] * temp + self.highpass[HILP_A_B0] * (1.0 - temp);
            self.highpass[HILP_A1] =
                self.highpass[HILP_A_A1] * temp + self.highpass[HILP_A_B1] * (1.0 - temp);
            self.highpass[HILP_B1] =
                self.highpass[HILP_B_A1] * temp + self.highpass[HILP_B_B1] * (1.0 - temp);
            self.highpass[HILP_B2] =
                self.highpass[HILP_B_A2] * temp + self.highpass[HILP_B_B2] * (1.0 - temp);
            self.highpass[HILP_C0] =
                self.highpass[HILP_C_A0] * temp + self.highpass[HILP_C_B0] * (1.0 - temp);
            self.highpass[HILP_C1] =
                self.highpass[HILP_C_A1] * temp + self.highpass[HILP_C_B1] * (1.0 - temp);
            self.highpass[HILP_D1] =
                self.highpass[HILP_D_A1] * temp + self.highpass[HILP_D_B1] * (1.0 - temp);
            self.highpass[HILP_D2] =
                self.highpass[HILP_D_A2] * temp + self.highpass[HILP_D_B2] * (1.0 - temp);
            self.highpass[HILP_E0] =
                self.highpass[HILP_E_A0] * temp + self.highpass[HILP_E_B0] * (1.0 - temp);
            self.highpass[HILP_E1] =
                self.highpass[HILP_E_A1] * temp + self.highpass[HILP_E_B1] * (1.0 - temp);
            self.highpass[HILP_F1] =
                self.highpass[HILP_F_A1] * temp + self.highpass[HILP_F_B1] * (1.0 - temp);
            self.highpass[HILP_F2] =
                self.highpass[HILP_F_A2] * temp + self.highpass[HILP_F_B2] * (1.0 - temp);
            self.lowpass[HILP_A0] =
                self.lowpass[HILP_A_A0] * temp + self.lowpass[HILP_A_B0] * (1.0 - temp);
            self.lowpass[HILP_A1] =
                self.lowpass[HILP_A_A1] * temp + self.lowpass[HILP_A_B1] * (1.0 - temp);
            self.lowpass[HILP_B1] =
                self.lowpass[HILP_B_A1] * temp + self.lowpass[HILP_B_B1] * (1.0 - temp);
            self.lowpass[HILP_B2] =
                self.lowpass[HILP_B_A2] * temp + self.lowpass[HILP_B_B2] * (1.0 - temp);
            self.lowpass[HILP_C0] =
                self.lowpass[HILP_C_A0] * temp + self.lowpass[HILP_C_B0] * (1.0 - temp);
            self.lowpass[HILP_C1] =
                self.lowpass[HILP_C_A1] * temp + self.lowpass[HILP_C_B1] * (1.0 - temp);
            self.lowpass[HILP_D1] =
                self.lowpass[HILP_D_A1] * temp + self.lowpass[HILP_D_B1] * (1.0 - temp);
            self.lowpass[HILP_D2] =
                self.lowpass[HILP_D_A2] * temp + self.lowpass[HILP_D_B2] * (1.0 - temp);
            self.lowpass[HILP_E0] =
                self.lowpass[HILP_E_A0] * temp + self.lowpass[HILP_E_B0] * (1.0 - temp);
            self.lowpass[HILP_E1] =
                self.lowpass[HILP_E_A1] * temp + self.lowpass[HILP_E_B1] * (1.0 - temp);
            self.lowpass[HILP_F1] =
                self.lowpass[HILP_F_A1] * temp + self.lowpass[HILP_F_B1] * (1.0 - temp);
            self.lowpass[HILP_F2] =
                self.lowpass[HILP_F_A2] * temp + self.lowpass[HILP_F_B2] * (1.0 - temp);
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
                    input_sample_r * self.highpass[HILP_A0] + self.highpass[HILP_A_R1];
                self.highpass[HILP_A_R1] = input_sample_r * self.highpass[HILP_A1]
                    - self.highpass[HILP_TEMP] * self.highpass[HILP_B1]
                    + self.highpass[HILP_A_R2];
                self.highpass[HILP_A_R2] = input_sample_r * self.highpass[HILP_A0]
                    - self.highpass[HILP_TEMP] * self.highpass[HILP_B2];
                input_sample_r = self.highpass[HILP_TEMP];
            } else {
                self.highpass[HILP_A_R1] = {
                    self.highpass[HILP_A_R2] = {
                        self.highpass[HILP_A_L1] = {
                            self.highpass[HILP_A_L2] = 0.0;
                            self.highpass[HILP_A_L2]
                        };
                        self.highpass[HILP_A_L1]
                    };
                    self.highpass[HILP_A_R2]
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
                    input_sample_r * self.lowpass[HILP_A0] + self.lowpass[HILP_A_R1];
                self.lowpass[HILP_A_R1] = input_sample_r * self.lowpass[HILP_A1]
                    - self.lowpass[HILP_TEMP] * self.lowpass[HILP_B1]
                    + self.lowpass[HILP_A_R2];
                self.lowpass[HILP_A_R2] = input_sample_r * self.lowpass[HILP_A0]
                    - self.lowpass[HILP_TEMP] * self.lowpass[HILP_B2];
                input_sample_r = self.lowpass[HILP_TEMP];
            } else {
                self.lowpass[HILP_A_R1] = {
                    self.lowpass[HILP_A_R2] = {
                        self.lowpass[HILP_A_L1] = {
                            self.lowpass[HILP_A_L2] = 0.0;
                            self.lowpass[HILP_A_L2]
                        };
                        self.lowpass[HILP_A_L1]
                    };
                    self.lowpass[HILP_A_R2]
                };
            }
            if input_sample_l > 1.0 {
                input_sample_l = 1.0;
            } else if input_sample_l > 0.0 {
                input_sample_l = -f64::exp_m1(f64::ln_1p(-input_sample_l) * 0.6180339887498949);
            }
            if input_sample_l < -1.0 {
                input_sample_l = -1.0;
            } else if input_sample_l < 0.0 {
                input_sample_l = f64::exp_m1(f64::ln_1p(input_sample_l) * 0.6180339887498949);
            }
            if input_sample_r > 1.0 {
                input_sample_r = 1.0;
            } else if input_sample_r > 0.0 {
                input_sample_r = -f64::exp_m1(f64::ln_1p(-input_sample_r) * 0.6180339887498949);
            }
            if input_sample_r < -1.0 {
                input_sample_r = -1.0;
            } else if input_sample_r < 0.0 {
                input_sample_r = f64::exp_m1(f64::ln_1p(input_sample_r) * 0.6180339887498949);
            }
            if highpass_engage {
                self.highpass[HILP_TEMP] =
                    input_sample_l * self.highpass[HILP_C0] + self.highpass[HILP_C_L1];
                self.highpass[HILP_C_L1] = input_sample_l * self.highpass[HILP_C1]
                    - self.highpass[HILP_TEMP] * self.highpass[HILP_D1]
                    + self.highpass[HILP_C_L2];
                self.highpass[HILP_C_L2] = input_sample_l * self.highpass[HILP_C0]
                    - self.highpass[HILP_TEMP] * self.highpass[HILP_D2];
                input_sample_l = self.highpass[HILP_TEMP];
                self.highpass[HILP_TEMP] =
                    input_sample_r * self.highpass[HILP_C0] + self.highpass[HILP_C_R1];
                self.highpass[HILP_C_R1] = input_sample_r * self.highpass[HILP_C1]
                    - self.highpass[HILP_TEMP] * self.highpass[HILP_D1]
                    + self.highpass[HILP_C_R2];
                self.highpass[HILP_C_R2] = input_sample_r * self.highpass[HILP_C0]
                    - self.highpass[HILP_TEMP] * self.highpass[HILP_D2];
                input_sample_r = self.highpass[HILP_TEMP];
            } else {
                self.highpass[HILP_C_R1] = {
                    self.highpass[HILP_C_R2] = {
                        self.highpass[HILP_C_L1] = {
                            self.highpass[HILP_C_L2] = 0.0;
                            self.highpass[HILP_C_L2]
                        };
                        self.highpass[HILP_C_L1]
                    };
                    self.highpass[HILP_C_R2]
                };
            }
            if lowpass_engage {
                self.lowpass[HILP_TEMP] =
                    input_sample_l * self.lowpass[HILP_C0] + self.lowpass[HILP_C_L1];
                self.lowpass[HILP_C_L1] = input_sample_l * self.lowpass[HILP_C1]
                    - self.lowpass[HILP_TEMP] * self.lowpass[HILP_D1]
                    + self.lowpass[HILP_C_L2];
                self.lowpass[HILP_C_L2] = input_sample_l * self.lowpass[HILP_C0]
                    - self.lowpass[HILP_TEMP] * self.lowpass[HILP_D2];
                input_sample_l = self.lowpass[HILP_TEMP];
                self.lowpass[HILP_TEMP] =
                    input_sample_r * self.lowpass[HILP_C0] + self.lowpass[HILP_C_R1];
                self.lowpass[HILP_C_R1] = input_sample_r * self.lowpass[HILP_C1]
                    - self.lowpass[HILP_TEMP] * self.lowpass[HILP_D1]
                    + self.lowpass[HILP_C_R2];
                self.lowpass[HILP_C_R2] = input_sample_r * self.lowpass[HILP_C0]
                    - self.lowpass[HILP_TEMP] * self.lowpass[HILP_D2];
                input_sample_r = self.lowpass[HILP_TEMP];
            } else {
                self.lowpass[HILP_C_R1] = {
                    self.lowpass[HILP_C_R2] = {
                        self.lowpass[HILP_C_L1] = {
                            self.lowpass[HILP_C_L2] = 0.0;
                            self.lowpass[HILP_C_L2]
                        };
                        self.lowpass[HILP_C_L1]
                    };
                    self.lowpass[HILP_C_R2]
                };
            }
            if !eq_off {
                let mut treble_fast_l: f64 = input_sample_l;
                let mut out_sample: f64 =
                    treble_fast_l * self.high_fast[BIQ_A0] + self.high_fast[BIQ_S_L1];
                self.high_fast[BIQ_S_L1] = treble_fast_l * self.high_fast[BIQ_A1]
                    - out_sample * self.high_fast[BIQ_B1]
                    + self.high_fast[BIQ_S_L2];
                self.high_fast[BIQ_S_L2] =
                    treble_fast_l * self.high_fast[BIQ_A2] - out_sample * self.high_fast[BIQ_B2];
                let mut mid_fast_l: f64 = out_sample;
                treble_fast_l -= mid_fast_l;
                out_sample = mid_fast_l * self.low_fast[BIQ_A0] + self.low_fast[BIQ_S_L1];
                self.low_fast[BIQ_S_L1] = mid_fast_l * self.low_fast[BIQ_A1]
                    - out_sample * self.low_fast[BIQ_B1]
                    + self.low_fast[BIQ_S_L2];
                self.low_fast[BIQ_S_L2] =
                    mid_fast_l * self.low_fast[BIQ_A2] - out_sample * self.low_fast[BIQ_B2];
                let mut bass_fast_l: f64 = out_sample;
                mid_fast_l -= bass_fast_l;
                treble_fast_l =
                    bass_fast_l * bass_gain + mid_fast_l * mid_gain + treble_fast_l * treble_gain;
                self.high_fast_liir =
                    self.high_fast_liir * high_coef + treble_fast_l * (1.0 - high_coef);
                mid_fast_l = self.high_fast_liir;
                treble_fast_l -= mid_fast_l;
                self.low_fast_liir = self.low_fast_liir * low_coef + mid_fast_l * (1.0 - low_coef);
                bass_fast_l = self.low_fast_liir;
                mid_fast_l -= bass_fast_l;
                input_sample_l =
                    bass_fast_l * bass_gain + mid_fast_l * mid_gain + treble_fast_l * treble_gain;
                let mut treble_fast_r: f64 = input_sample_r;
                out_sample = treble_fast_r * self.high_fast[BIQ_A0] + self.high_fast[BIQ_S_R1];
                self.high_fast[BIQ_S_R1] = treble_fast_r * self.high_fast[BIQ_A1]
                    - out_sample * self.high_fast[BIQ_B1]
                    + self.high_fast[BIQ_S_R2];
                self.high_fast[BIQ_S_R2] =
                    treble_fast_r * self.high_fast[BIQ_A2] - out_sample * self.high_fast[BIQ_B2];
                let mut mid_fast_r: f64 = out_sample;
                treble_fast_r -= mid_fast_r;
                out_sample = mid_fast_r * self.low_fast[BIQ_A0] + self.low_fast[BIQ_S_R1];
                self.low_fast[BIQ_S_R1] = mid_fast_r * self.low_fast[BIQ_A1]
                    - out_sample * self.low_fast[BIQ_B1]
                    + self.low_fast[BIQ_S_R2];
                self.low_fast[BIQ_S_R2] =
                    mid_fast_r * self.low_fast[BIQ_A2] - out_sample * self.low_fast[BIQ_B2];
                let mut bass_fast_r: f64 = out_sample;
                mid_fast_r -= bass_fast_r;
                treble_fast_r =
                    bass_fast_r * bass_gain + mid_fast_r * mid_gain + treble_fast_r * treble_gain;
                self.high_fast_riir =
                    self.high_fast_riir * high_coef + treble_fast_r * (1.0 - high_coef);
                mid_fast_r = self.high_fast_riir;
                treble_fast_r -= mid_fast_r;
                self.low_fast_riir = self.low_fast_riir * low_coef + mid_fast_r * (1.0 - low_coef);
                bass_fast_r = self.low_fast_riir;
                mid_fast_r -= bass_fast_r;
                input_sample_r =
                    bass_fast_r * bass_gain + mid_fast_r * mid_gain + treble_fast_r * treble_gain;
            }
            if bez_c_thresh > 0.0 {
                input_sample_l *= bez_c_thresh * 0.5 + 1.0;
                input_sample_r *= bez_c_thresh * 0.5 + 1.0;
                self.bez_comp_f[BEZ_CYCLE] += bez_rez;
                self.bez_comp_f[BEZ_CTRL] +=
                    f64::max(f64::abs(input_sample_l), f64::abs(input_sample_r)) * bez_rez;
                if self.bez_comp_f[BEZ_CYCLE] > 1.0 {
                    self.bez_comp_f[BEZ_CYCLE] -= 1.0;
                    self.bez_comp_f[BEZ_C] = self.bez_comp_f[BEZ_B];
                    self.bez_comp_f[BEZ_B] = self.bez_comp_f[BEZ_A];
                    self.bez_comp_f[BEZ_A] = self.bez_comp_f[BEZ_CTRL];
                    self.bez_comp_f[BEZ_CTRL] = 0.0;
                }
                self.bez_comp_s[BEZ_CYCLE] += slo_rez;
                self.bez_comp_s[BEZ_CTRL] +=
                    f64::max(f64::abs(input_sample_l), f64::abs(input_sample_r)) * slo_rez;
                if self.bez_comp_s[BEZ_CYCLE] > 1.0 {
                    self.bez_comp_s[BEZ_CYCLE] -= 1.0;
                    self.bez_comp_s[BEZ_C] = self.bez_comp_s[BEZ_B];
                    self.bez_comp_s[BEZ_B] = self.bez_comp_s[BEZ_A];
                    self.bez_comp_s[BEZ_A] = self.bez_comp_s[BEZ_CTRL];
                    self.bez_comp_s[BEZ_CTRL] = 0.0;
                }
                let cbf: f64 = self.bez_comp_f[BEZ_C] * (1.0 - self.bez_comp_f[BEZ_CYCLE])
                    + self.bez_comp_f[BEZ_B] * self.bez_comp_f[BEZ_CYCLE];
                let baf: f64 = self.bez_comp_f[BEZ_B] * (1.0 - self.bez_comp_f[BEZ_CYCLE])
                    + self.bez_comp_f[BEZ_A] * self.bez_comp_f[BEZ_CYCLE];
                let cbaf: f64 = (self.bez_comp_f[BEZ_B]
                    + cbf * (1.0 - self.bez_comp_f[BEZ_CYCLE])
                    + baf * self.bez_comp_f[BEZ_CYCLE])
                    * 0.5;
                let cbs: f64 = self.bez_comp_s[BEZ_C] * (1.0 - self.bez_comp_s[BEZ_CYCLE])
                    + self.bez_comp_s[BEZ_B] * self.bez_comp_s[BEZ_CYCLE];
                let bas: f64 = self.bez_comp_s[BEZ_B] * (1.0 - self.bez_comp_s[BEZ_CYCLE])
                    + self.bez_comp_s[BEZ_A] * self.bez_comp_s[BEZ_CYCLE];
                let cbas: f64 = (self.bez_comp_s[BEZ_B]
                    + cbs * (1.0 - self.bez_comp_s[BEZ_CYCLE])
                    + bas * self.bez_comp_s[BEZ_CYCLE])
                    * 0.5;
                let mut cba_max: f64 = f64::max(cbas, cbaf);
                if cba_max > 0.0 {
                    cba_max = 1.0 / cba_max;
                }
                let cba_fade: f64 = (cbas * -cba_max + cbaf * cba_max + 1.0) * 0.5;
                input_sample_l *= 1.0
                    - f64::min(
                        (cbas * (1.0 - cba_fade) + cbaf * cba_fade) * bez_c_thresh,
                        1.0,
                    );
                input_sample_r *= 1.0
                    - f64::min(
                        (cbas * (1.0 - cba_fade) + cbaf * cba_fade) * bez_c_thresh,
                        1.0,
                    );
            } else {
                self.bez_comp_f[BEZ_CTRL] = 0.0;
                self.bez_comp_s[BEZ_CTRL] = 0.0;
            }
            if highpass_engage {
                self.highpass[HILP_TEMP] =
                    input_sample_l * self.highpass[HILP_E0] + self.highpass[HILP_E_L1];
                self.highpass[HILP_E_L1] = input_sample_l * self.highpass[HILP_E1]
                    - self.highpass[HILP_TEMP] * self.highpass[HILP_F1]
                    + self.highpass[HILP_E_L2];
                self.highpass[HILP_E_L2] = input_sample_l * self.highpass[HILP_E0]
                    - self.highpass[HILP_TEMP] * self.highpass[HILP_F2];
                input_sample_l = self.highpass[HILP_TEMP];
                self.highpass[HILP_TEMP] =
                    input_sample_r * self.highpass[HILP_E0] + self.highpass[HILP_E_R1];
                self.highpass[HILP_E_R1] = input_sample_r * self.highpass[HILP_E1]
                    - self.highpass[HILP_TEMP] * self.highpass[HILP_F1]
                    + self.highpass[HILP_E_R2];
                self.highpass[HILP_E_R2] = input_sample_r * self.highpass[HILP_E0]
                    - self.highpass[HILP_TEMP] * self.highpass[HILP_F2];
                input_sample_r = self.highpass[HILP_TEMP];
            } else {
                self.highpass[HILP_E_R1] = {
                    self.highpass[HILP_E_R2] = {
                        self.highpass[HILP_E_L1] = {
                            self.highpass[HILP_E_L2] = 0.0;
                            self.highpass[HILP_E_L2]
                        };
                        self.highpass[HILP_E_L1]
                    };
                    self.highpass[HILP_E_R2]
                };
            }
            if lowpass_engage {
                self.lowpass[HILP_TEMP] =
                    input_sample_l * self.lowpass[HILP_E0] + self.lowpass[HILP_E_L1];
                self.lowpass[HILP_E_L1] = input_sample_l * self.lowpass[HILP_E1]
                    - self.lowpass[HILP_TEMP] * self.lowpass[HILP_F1]
                    + self.lowpass[HILP_E_L2];
                self.lowpass[HILP_E_L2] = input_sample_l * self.lowpass[HILP_E0]
                    - self.lowpass[HILP_TEMP] * self.lowpass[HILP_F2];
                input_sample_l = self.lowpass[HILP_TEMP];
                self.lowpass[HILP_TEMP] =
                    input_sample_r * self.lowpass[HILP_E0] + self.lowpass[HILP_E_R1];
                self.lowpass[HILP_E_R1] = input_sample_r * self.lowpass[HILP_E1]
                    - self.lowpass[HILP_TEMP] * self.lowpass[HILP_F1]
                    + self.lowpass[HILP_E_R2];
                self.lowpass[HILP_E_R2] = input_sample_r * self.lowpass[HILP_E0]
                    - self.lowpass[HILP_TEMP] * self.lowpass[HILP_F2];
                input_sample_r = self.lowpass[HILP_TEMP];
            } else {
                self.lowpass[HILP_E_R1] = {
                    self.lowpass[HILP_E_R2] = {
                        self.lowpass[HILP_E_L1] = {
                            self.lowpass[HILP_E_L2] = 0.0;
                            self.lowpass[HILP_E_L2]
                        };
                        self.lowpass[HILP_E_L1]
                    };
                    self.lowpass[HILP_E_R2]
                };
            }
            let mut gain_r: f64 = self.pan_a * temp + self.pan_b * (1.0 - temp);
            let mut gain_l: f64 = 1.57079633 - gain_r;
            gain_r = f64::sin(gain_r);
            gain_l = f64::sin(gain_l);
            let mut gain: f64 = self.in_trim_a * temp + self.in_trim_b * (1.0 - temp);
            if gain > 1.0 {
                gain *= gain;
            }
            if gain < 1.0 {
                gain = 1.0 - f64::powf(1.0 - gain, 2.0);
            }
            gain *= 2.0;
            input_sample_l = input_sample_l * gain_l * gain;
            input_sample_r = input_sample_r * gain_r * gain;
            let mut dark_sample_l: f64 = input_sample_l;
            let mut dark_sample_r: f64 = input_sample_r;
            if self.avg_pos > 31 {
                self.avg_pos = 0;
            }
            if spacing > 31 {
                self.avg32_l[self.avg_pos as usize] = dark_sample_l;
                self.avg32_r[self.avg_pos as usize] = dark_sample_r;
                dark_sample_l = 0.0;
                dark_sample_r = 0.0;
                for x in 0i32..32 {
                    dark_sample_l += self.avg32_l[x as usize];
                    dark_sample_r += self.avg32_r[x as usize];
                }
                dark_sample_l /= 32.0;
                dark_sample_r /= 32.0;
            }
            if spacing > 15 {
                self.avg16_l[(self.avg_pos % 16) as usize] = dark_sample_l;
                self.avg16_r[(self.avg_pos % 16) as usize] = dark_sample_r;
                dark_sample_l = 0.0;
                dark_sample_r = 0.0;
                for x in 0i32..16 {
                    dark_sample_l += self.avg16_l[x as usize];
                    dark_sample_r += self.avg16_r[x as usize];
                }
                dark_sample_l /= 16.0;
                dark_sample_r /= 16.0;
            }
            if spacing > 7 {
                self.avg8_l[(self.avg_pos % 8) as usize] = dark_sample_l;
                self.avg8_r[(self.avg_pos % 8) as usize] = dark_sample_r;
                dark_sample_l = 0.0;
                dark_sample_r = 0.0;
                for x in 0i32..8 {
                    dark_sample_l += self.avg8_l[x as usize];
                    dark_sample_r += self.avg8_r[x as usize];
                }
                dark_sample_l /= 8.0;
                dark_sample_r /= 8.0;
            }
            if spacing > 3 {
                self.avg4_l[(self.avg_pos % 4) as usize] = dark_sample_l;
                self.avg4_r[(self.avg_pos % 4) as usize] = dark_sample_r;
                dark_sample_l = 0.0;
                dark_sample_r = 0.0;
                for x in 0i32..4 {
                    dark_sample_l += self.avg4_l[x as usize];
                    dark_sample_r += self.avg4_r[x as usize];
                }
                dark_sample_l /= 4.0;
                dark_sample_r /= 4.0;
            }
            if spacing > 1 {
                self.avg2_l[(self.avg_pos % 2) as usize] = dark_sample_l;
                self.avg2_r[(self.avg_pos % 2) as usize] = dark_sample_r;
                dark_sample_l = 0.0;
                dark_sample_r = 0.0;
                for x in 0i32..2 {
                    dark_sample_l += self.avg2_l[x as usize];
                    dark_sample_r += self.avg2_r[x as usize];
                }
                dark_sample_l /= 2.0;
                dark_sample_r /= 2.0;
            }
            self.avg_pos += 1;
            self.last_slew_l += f64::abs(self.last_slewple_l - input_sample_l);
            self.last_slewple_l = input_sample_l;
            let avg_slew_l: f64 = f64::min(
                self.last_slew_l * self.last_slew_l * (0.0635 - overallscale * 0.0018436),
                1.0,
            );
            self.last_slew_l = f64::max(self.last_slew_l * 0.78, 2.3999632297286535);
            self.last_slew_r += f64::abs(self.last_slewple_r - input_sample_r);
            self.last_slewple_r = input_sample_r;
            let avg_slew_r: f64 = f64::min(
                self.last_slew_r * self.last_slew_r * (0.0635 - overallscale * 0.0018436),
                1.0,
            );
            self.last_slew_r = f64::max(self.last_slew_r * 0.78, 2.3999632297286535);
            input_sample_l = input_sample_l * (1.0 - avg_slew_l) + dark_sample_l * avg_slew_l;
            input_sample_r = input_sample_r * (1.0 - avg_slew_r) + dark_sample_r * avg_slew_r;
            input_sample_l = input_sample_l.clamp(-2.032610446872596, 2.032610446872596);
            let mut x_: f64 = input_sample_l * input_sample_l;
            let mut sat: f64 = input_sample_l * x_;
            input_sample_l -= sat * 0.125;
            sat *= x_;
            input_sample_l += sat * 0.0078125;
            sat *= x_;
            input_sample_l -= sat * 0.000244140625;
            sat *= x_;
            input_sample_l += sat * 3.814697265625e-06;
            sat *= x_;
            input_sample_l -= sat * 2.9802322387695312e-08;

            input_sample_r = input_sample_r.clamp(-2.032610446872596, 2.032610446872596);
            x_ = input_sample_r * input_sample_r;
            sat = input_sample_r * x_;
            input_sample_r -= sat * 0.125;
            sat *= x_;
            input_sample_r += sat * 0.0078125;
            sat *= x_;
            input_sample_r -= sat * 0.000244140625;
            sat *= x_;
            input_sample_r += sat * 3.814697265625e-06;
            sat *= x_;
            input_sample_r -= sat * 2.9802322387695312e-08;

            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
