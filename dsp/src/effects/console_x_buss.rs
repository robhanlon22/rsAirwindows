//! ConsoleXBuss · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ConsoleXBuss",
    "rscnxb",
    &[
        Parameter::new("Highpas", 0.0),
        Parameter::new("Lowpass", 0.0),
        Parameter::new("Air", 0.5),
        Parameter::new("Fire", 0.5),
        Parameter::new("Stone", 0.5),
        Parameter::new("Range", 0.5),
        Parameter::new("FC Thrs", 1.0),
        Parameter::new("SC Thrs", 1.0),
        Parameter::new("FC Rati", 1.0),
        Parameter::new("SC Rati", 1.0),
        Parameter::new("FC Atk", 0.5),
        Parameter::new("SC Atk", 0.5),
        Parameter::new("FC Rls", 0.5),
        Parameter::new("SC Rls", 0.5),
        Parameter::new("FG Thrs", 0.0),
        Parameter::new("SG Thrs", 0.0),
        Parameter::new("FG Rati", 1.0),
        Parameter::new("SG Rati", 1.0),
        Parameter::new("FG Sust", 0.5),
        Parameter::new("SG Sust", 0.5),
        Parameter::new("FG Rls", 0.5),
        Parameter::new("SG Rls", 0.5),
        Parameter::new("Tr Freq", 0.5),
        Parameter::new("Treble", 0.5),
        Parameter::new("Tr Reso", 0.5),
        Parameter::new("HM Freq", 0.5),
        Parameter::new("HighMid", 0.5),
        Parameter::new("HM Reso", 0.5),
        Parameter::new("LM Freq", 0.5),
        Parameter::new("LowMid", 0.5),
        Parameter::new("LM Reso", 0.5),
        Parameter::new("Bs Freq", 0.5),
        Parameter::new("Bass", 0.5),
        Parameter::new("Bs Reso", 0.5),
        Parameter::new("Top dB", 0.5).linear(70.0, 140.0).unit("dB"),
        Parameter::new("Pan", 0.5),
        Parameter::new("Fader", 0.5),
    ],
);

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
const PV_AL1: usize = 0;
const PV_SL1: usize = 1;
const ACC_SL1: usize = 2;
const ACC2_SL1: usize = 3;
const PV_AL2: usize = 4;
const PV_SL2: usize = 5;
const ACC_SL2: usize = 6;
const ACC2_SL2: usize = 7;
const PV_AL3: usize = 8;
const PV_SL3: usize = 9;
const ACC_SL3: usize = 10;
const PV_AL4: usize = 11;
const PV_SL4: usize = 12;
const GNDAVG_L: usize = 13;
const OUT_AL: usize = 14;
const GAIN_AL: usize = 15;
const PV_AR1: usize = 16;
const PV_SR1: usize = 17;
const ACC_SR1: usize = 18;
const ACC2_SR1: usize = 19;
const PV_AR2: usize = 20;
const PV_SR2: usize = 21;
const ACC_SR2: usize = 22;
const ACC2_SR2: usize = 23;
const PV_AR3: usize = 24;
const PV_SR3: usize = 25;
const ACC_SR3: usize = 26;
const PV_AR4: usize = 27;
const PV_SR4: usize = 28;
const GNDAVG_R: usize = 29;
const OUT_AR: usize = 30;
const GAIN_AR: usize = 31;
const PREV_SAMP_L1: usize = 0;
const PREV_SLEW_L1: usize = 1;
const ACC_SLEW_L1: usize = 2;
const PREV_SAMP_L2: usize = 3;
const PREV_SLEW_L2: usize = 4;
const ACC_SLEW_L2: usize = 5;
const PREV_SAMP_L3: usize = 6;
const PREV_SLEW_L3: usize = 7;
const ACC_SLEW_L3: usize = 8;
const KAL_GAIN_L: usize = 9;
const KAL_OUT_L: usize = 10;
const PREV_SAMP_R1: usize = 11;
const PREV_SLEW_R1: usize = 12;
const ACC_SLEW_R1: usize = 13;
const PREV_SAMP_R2: usize = 14;
const PREV_SLEW_R2: usize = 15;
const ACC_SLEW_R2: usize = 16;
const PREV_SAMP_R3: usize = 17;
const PREV_SLEW_R3: usize = 18;
const ACC_SLEW_R3: usize = 19;
const KAL_GAIN_R: usize = 20;
const KAL_OUT_R: usize = 21;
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
const DSC_BUF: i32 = 90;
#[derive(Debug)]
struct State {
    highpass: [f64; 50],
    lowpass: [f64; 50],
    air_: [f64; 32],
    kal: [f64; 22],
    fire_comp_l: f64,
    fire_comp_r: f64,
    fire_gate: f64,
    stone_comp_l: f64,
    stone_comp_r: f64,
    stone_gate: f64,
    air_gain_a: f64,
    air_gain_b: f64,
    fire_gain_a: f64,
    fire_gain_b: f64,
    stone_gain_a: f64,
    stone_gain_b: f64,
    high: [f64; 32],
    hmid: [f64; 32],
    lmid: [f64; 32],
    bass: [f64; 32],
    d_ba_l: [f64; 95],
    d_ba_r: [f64; 95],
    d_ba_pos_l: f64,
    d_ba_pos_r: f64,
    d_ba_xl: i32,
    d_ba_xr: i32,
    pan_a: f64,
    pan_b: f64,
    in_trim_a: f64,
    in_trim_b: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            highpass: [0.0; 50],
            lowpass: [0.0; 50],
            air_: [0.0; 32],
            kal: [0.0; 22],
            fire_comp_l: 1.0,
            fire_comp_r: 1.0,
            fire_gate: 1.0,
            stone_comp_l: 1.0,
            stone_comp_r: 1.0,
            stone_gate: 1.0,
            air_gain_a: 0.5,
            air_gain_b: 0.5,
            fire_gain_a: 0.5,
            fire_gain_b: 0.5,
            stone_gain_a: 0.5,
            stone_gain_b: 0.5,
            high: [0.0; 32],
            hmid: [0.0; 32],
            lmid: [0.0; 32],
            bass: [0.0; 32],
            d_ba_l: [0.0; 95],
            d_ba_r: [0.0; 95],
            d_ba_pos_l: 0.0,
            d_ba_pos_r: 0.0,
            d_ba_xl: 1,
            d_ba_xr: 1,
            pan_a: 0.5,
            pan_b: 0.5,
            in_trim_a: 1.0,
            in_trim_b: 1.0,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<37> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 37],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_highpas, control_lowpass, control_air, control_fire, control_stone, control_range, control_fc_thrs, control_sc_thrs, control_fc_rati, control_sc_rati, control_fc_atk, control_sc_atk, control_fc_rls, control_sc_rls, control_fg_thrs, control_sg_thrs, control_fg_rati, control_sg_rati, control_fg_sust, control_sg_sust, control_fg_rls, control_sg_rls, control_tr_freq, control_treble, control_tr_reso, control_hm_freq, control_high_mid, control_hm_reso, control_lm_freq, control_low_mid, control_lm_reso, control_bs_freq, control_bass, control_bs_reso, control_top_d_b, control_pan, control_fader] =
            params;
        let mut sample_frames = left.len() as i32;
        let in_frames_to_process: i32 = sample_frames;
        let overallscale = crate::math::scale(sample_rate);
        self.highpass[HILP_FREQ] =
            (f64::powf(f64::from(control_highpas), 3.0) * 24000.0 + 10.0) / sample_rate;
        if self.highpass[HILP_FREQ] > 0.495 {
            self.highpass[HILP_FREQ] = 0.495;
        }
        let mut highpass_engage: bool = true;
        if f64::from(control_highpas) == 0.0 {
            highpass_engage = false;
        }
        self.lowpass[HILP_FREQ] =
            (f64::powf(1.0 - f64::from(control_lowpass), 3.0) * 24000.0 + 10.0) / sample_rate;
        if self.lowpass[HILP_FREQ] > 0.495 {
            self.lowpass[HILP_FREQ] = 0.495;
        }
        let mut lowpass_engage: bool = true;
        if f64::from(control_lowpass) == 0.0 {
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
        let mut k = f64::tan(std::f64::consts::PI * self.highpass[HILP_FREQ]);
        let mut norm: f64 = 1.0 / (1.0 + k / 1.93185165 + k * k);
        self.highpass[HILP_A_B0] = norm;
        self.highpass[HILP_A_B1] = -2.0 * self.highpass[HILP_A_B0];
        self.highpass[HILP_B_B1] = 2.0 * (k * k - 1.0) * norm;
        self.highpass[HILP_B_B2] = (1.0 - k / 1.93185165 + k * k) * norm;
        norm = 1.0 / (1.0 + k / 0.70710678 + k * k);
        self.highpass[HILP_C_B0] = norm;
        self.highpass[HILP_C_B1] = -2.0 * self.highpass[HILP_C_B0];
        self.highpass[HILP_D_B1] = 2.0 * (k * k - 1.0) * norm;
        self.highpass[HILP_D_B2] = (1.0 - k / 0.70710678 + k * k) * norm;
        norm = 1.0 / (1.0 + k / 0.51763809 + k * k);
        self.highpass[HILP_E_B0] = norm;
        self.highpass[HILP_E_B1] = -2.0 * self.highpass[HILP_E_B0];
        self.highpass[HILP_F_B1] = 2.0 * (k * k - 1.0) * norm;
        self.highpass[HILP_F_B2] = (1.0 - k / 0.51763809 + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.lowpass[HILP_FREQ]);
        norm = 1.0 / (1.0 + k / 1.93185165 + k * k);
        self.lowpass[HILP_A_B0] = k * k * norm;
        self.lowpass[HILP_A_B1] = 2.0 * self.lowpass[HILP_A_B0];
        self.lowpass[HILP_B_B1] = 2.0 * (k * k - 1.0) * norm;
        self.lowpass[HILP_B_B2] = (1.0 - k / 1.93185165 + k * k) * norm;
        norm = 1.0 / (1.0 + k / 0.70710678 + k * k);
        self.lowpass[HILP_C_B0] = k * k * norm;
        self.lowpass[HILP_C_B1] = 2.0 * self.lowpass[HILP_C_B0];
        self.lowpass[HILP_D_B1] = 2.0 * (k * k - 1.0) * norm;
        self.lowpass[HILP_D_B2] = (1.0 - k / 0.70710678 + k * k) * norm;
        norm = 1.0 / (1.0 + k / 0.51763809 + k * k);
        self.lowpass[HILP_E_B0] = k * k * norm;
        self.lowpass[HILP_E_B1] = 2.0 * self.lowpass[HILP_E_B0];
        self.lowpass[HILP_F_B1] = 2.0 * (k * k - 1.0) * norm;
        self.lowpass[HILP_F_B2] = (1.0 - k / 0.51763809 + k * k) * norm;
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
        self.air_gain_a = self.air_gain_b;
        self.air_gain_b = f64::from(control_air) * 2.0;
        self.fire_gain_a = self.fire_gain_b;
        self.fire_gain_b = f64::from(control_fire) * 2.0;
        self.stone_gain_a = self.stone_gain_b;
        self.stone_gain_b = f64::from(control_stone) * 2.0;
        let kalman_range: f64 = 1.0 - f64::powf(f64::from(control_range), 2.0) / overallscale;
        let comp_f_thresh = f64::powf(f64::from(control_fc_thrs), 4.0);
        let comp_s_thresh = f64::powf(f64::from(control_sc_thrs), 4.0);
        let comp_f_ratio: f64 = 1.0 - f64::powf(1.0 - f64::from(control_fc_rati), 2.0);
        let comp_s_ratio: f64 = 1.0 - f64::powf(1.0 - f64::from(control_sc_rati), 2.0);
        let comp_f_attack: f64 =
            1.0 / ((f64::powf(f64::from(control_fc_atk), 3.0) * 5000.0 + 500.0) * overallscale);
        let comp_s_attack: f64 =
            1.0 / ((f64::powf(f64::from(control_sc_atk), 3.0) * 5000.0 + 500.0) * overallscale);
        let comp_f_release: f64 =
            1.0 / ((f64::powf(f64::from(control_fc_rls), 5.0) * 50000.0 + 500.0) * overallscale);
        let comp_s_release: f64 =
            1.0 / ((f64::powf(f64::from(control_sc_rls), 5.0) * 50000.0 + 500.0) * overallscale);
        let gate_f_thresh = f64::powf(f64::from(control_fg_thrs), 4.0);
        let gate_s_thresh = f64::powf(f64::from(control_sg_thrs), 4.0);
        let gate_f_ratio: f64 = 1.0 - f64::powf(1.0 - f64::from(control_fg_rati), 2.0);
        let gate_s_ratio: f64 = 1.0 - f64::powf(1.0 - f64::from(control_sg_rati), 2.0);
        let gate_f_sustain: f64 =
            std::f64::consts::FRAC_PI_2 * f64::powf(f64::from(control_fg_sust) + 1.0, 4.0);
        let gate_s_sustain: f64 =
            std::f64::consts::FRAC_PI_2 * f64::powf(f64::from(control_sg_sust) + 1.0, 4.0);
        let gate_f_release: f64 =
            1.0 / ((f64::powf(f64::from(control_fg_rls), 5.0) * 500000.0 + 500.0) * overallscale);
        let gate_s_release: f64 =
            1.0 / ((f64::powf(f64::from(control_sg_rls), 5.0) * 500000.0 + 500.0) * overallscale);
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
        k = f64::tan(std::f64::consts::PI * self.high[BIQS_FREQ]);
        norm = 1.0 / (1.0 + k / (self.high[BIQS_RESO] * 1.93185165) + k * k);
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
            (f64::powf(f64::from(control_lm_freq), 3.0) * 2200.0 + 200.0) / sample_rate;
        if self.lmid[BIQS_FREQ] < 0.0001 {
            self.lmid[BIQS_FREQ] = 0.0001;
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
        self.bass[BIQS_FREQ] =
            (f64::powf(f64::from(control_bs_freq), 3.0) * 570.0 + 30.0) / sample_rate;
        if self.bass[BIQS_FREQ] < 0.0001 {
            self.bass[BIQS_FREQ] = 0.0001;
        }
        self.bass[BIQS_NONLIN] = f64::from(control_bass);
        self.bass[BIQS_LEVEL] = self.bass[BIQS_NONLIN] * 2.0 - 1.0;
        if self.bass[BIQS_LEVEL] > 0.0 {
            self.bass[BIQS_LEVEL] *= 2.0;
        }
        self.bass[BIQS_RESO] = 0.5 + self.bass[BIQS_NONLIN] * 0.5 + f64::sqrt(self.bass[BIQS_FREQ])
            - (1.0 - f64::powf(1.0 - f64::from(control_bs_reso), 2.0))
            + 0.5
            + self.bass[BIQS_NONLIN] * 0.5;
        k = f64::tan(std::f64::consts::PI * self.bass[BIQS_FREQ]);
        norm = 1.0 / (1.0 + k / (self.bass[BIQS_RESO] * 1.93185165) + k * k);
        self.bass[BIQS_A0] = k / (self.bass[BIQS_RESO] * 1.93185165) * norm;
        self.bass[BIQS_B1] = 2.0 * (k * k - 1.0) * norm;
        self.bass[BIQS_B2] = (1.0 - k / (self.bass[BIQS_RESO] * 1.93185165) + k * k) * norm;
        norm = 1.0 / (1.0 + k / (self.bass[BIQS_RESO] * 0.70710678) + k * k);
        self.bass[BIQS_C0] = k / (self.bass[BIQS_RESO] * 0.70710678) * norm;
        self.bass[BIQS_D1] = 2.0 * (k * k - 1.0) * norm;
        self.bass[BIQS_D2] = (1.0 - k / (self.bass[BIQS_RESO] * 0.70710678) + k * k) * norm;
        norm = 1.0 / (1.0 + k / (self.bass[BIQS_RESO] * 0.51763809) + k * k);
        self.bass[BIQS_E0] = k / (self.bass[BIQS_RESO] * 0.51763809) * norm;
        self.bass[BIQS_F1] = 2.0 * (k * k - 1.0) * norm;
        self.bass[BIQS_F2] = (1.0 - k / (self.bass[BIQS_RESO] * 0.51763809) + k * k) * norm;
        let refd_b = f64::from(control_top_d_b) * 70.0 + 70.0;
        let topd_b: f64 = 7.5e-08 * f64::powf(10.0, refd_b / 20.0) * overallscale;
        self.pan_a = self.pan_b;
        self.pan_b = f64::from(control_pan) * 1.57079633;
        self.in_trim_a = self.in_trim_b;
        self.in_trim_b = f64::from(control_fader) * 2.0;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            sample_frames -= 1;
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut temp: f64 = f64::from(sample_frames) / f64::from(in_frames_to_process);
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
            let mut gain_r: f64 = self.pan_a * temp + self.pan_b * (1.0 - temp);
            let mut gain_l: f64 = 1.57079633 - gain_r;
            gain_r = f64::sin(gain_r);
            gain_l = f64::sin(gain_l);
            let mut gain: f64 = self.in_trim_a * temp + self.in_trim_b * (1.0 - temp);
            if gain > 1.0 {
                gain *= gain;
            } else {
                gain = 1.0 - f64::powf(1.0 - gain, 2.0);
            }
            gain *= 1.527864045000421;
            let mut air_gain: f64 = self.air_gain_a * temp + self.air_gain_b * (1.0 - temp);
            if air_gain > 1.0 {
                air_gain *= air_gain;
            } else {
                air_gain = 1.0 - f64::powf(1.0 - air_gain, 2.0);
            }
            let mut fire_gain: f64 = self.fire_gain_a * temp + self.fire_gain_b * (1.0 - temp);
            if fire_gain > 1.0 {
                fire_gain *= fire_gain;
            } else {
                fire_gain = 1.0 - f64::powf(1.0 - fire_gain, 2.0);
            }
            let mut fire_pad: f64 = fire_gain;
            if fire_pad > 1.0 {
                fire_pad = 1.0;
            }
            let mut stone_gain: f64 = self.stone_gain_a * temp + self.stone_gain_b * (1.0 - temp);
            if stone_gain > 1.0 {
                stone_gain *= stone_gain;
            } else {
                stone_gain = 1.0 - f64::powf(1.0 - stone_gain, 2.0);
            }
            let mut stone_pad: f64 = stone_gain;
            if stone_pad > 1.0 {
                stone_pad = 1.0;
            }
            if highpass_engage {
                self.highpass[HILP_TEMP] =
                    input_sample_l * self.highpass[HILP_A0] + self.highpass[HILP_A_L1];
                self.highpass[HILP_A_L1] = input_sample_l * self.highpass[HILP_A1]
                    - self.highpass[HILP_TEMP] * self.highpass[HILP_B1]
                    + self.highpass[HILP_A_L2];
                self.highpass[HILP_A_L2] = input_sample_l * self.highpass[HILP_A0]
                    - self.highpass[HILP_TEMP] * self.highpass[HILP_B2];
                crate::biquad::bound_history::<16>(&mut self.highpass, HILP_A_L1);
                input_sample_l = self.highpass[HILP_TEMP];
                self.highpass[HILP_TEMP] =
                    input_sample_r * self.highpass[HILP_A0] + self.highpass[HILP_A_R1];
                self.highpass[HILP_A_R1] = input_sample_r * self.highpass[HILP_A1]
                    - self.highpass[HILP_TEMP] * self.highpass[HILP_B1]
                    + self.highpass[HILP_A_R2];
                self.highpass[HILP_A_R2] = input_sample_r * self.highpass[HILP_A0]
                    - self.highpass[HILP_TEMP] * self.highpass[HILP_B2];
                crate::biquad::bound_history::<16>(&mut self.highpass, HILP_A_R1);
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
                crate::biquad::bound_history::<16>(&mut self.lowpass, HILP_A_L1);
                input_sample_l = self.lowpass[HILP_TEMP];
                self.lowpass[HILP_TEMP] =
                    input_sample_r * self.lowpass[HILP_A0] + self.lowpass[HILP_A_R1];
                self.lowpass[HILP_A_R1] = input_sample_r * self.lowpass[HILP_A1]
                    - self.lowpass[HILP_TEMP] * self.lowpass[HILP_B1]
                    + self.lowpass[HILP_A_R2];
                self.lowpass[HILP_A_R2] = input_sample_r * self.lowpass[HILP_A0]
                    - self.lowpass[HILP_TEMP] * self.lowpass[HILP_B2];
                crate::biquad::bound_history::<16>(&mut self.lowpass, HILP_A_R1);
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
            input_sample_l *= 1.618033988749895;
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
            input_sample_r *= 1.618033988749895;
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
            self.lmid[BIQS_OUT_L] = self.lmid[BIQS_TEMP];
            self.lmid[BIQS_OUT_L] *= self.lmid[BIQS_LEVEL];
            if self.lmid[BIQS_LEVEL] > 1.0 {
                self.lmid[BIQS_OUT_L] *= self.lmid[BIQS_LEVEL];
            }
            self.bass[BIQS_OUT_L] = input_sample_l * f64::abs(self.bass[BIQS_LEVEL]);
            self.bass[BIQS_DIS] = f64::abs(
                self.bass[BIQS_A0] * (1.0 + self.bass[BIQS_OUT_L] * self.bass[BIQS_NONLIN]),
            );
            if self.bass[BIQS_DIS] > 1.0 {
                self.bass[BIQS_DIS] = 1.0;
            }
            self.bass[BIQS_TEMP] =
                self.bass[BIQS_OUT_L] * self.bass[BIQS_DIS] + self.bass[BIQS_A_L1];
            self.bass[BIQS_A_L1] = self.bass[BIQS_A_L2] - self.bass[BIQS_TEMP] * self.bass[BIQS_B1];
            self.bass[BIQS_A_L2] = self.bass[BIQS_OUT_L] * -self.bass[BIQS_DIS]
                - self.bass[BIQS_TEMP] * self.bass[BIQS_B2];
            self.bass[BIQS_OUT_L] = self.bass[BIQS_TEMP];
            self.bass[BIQS_DIS] = f64::abs(
                self.bass[BIQS_C0] * (1.0 + self.bass[BIQS_OUT_L] * self.bass[BIQS_NONLIN]),
            );
            if self.bass[BIQS_DIS] > 1.0 {
                self.bass[BIQS_DIS] = 1.0;
            }
            self.bass[BIQS_TEMP] =
                self.bass[BIQS_OUT_L] * self.bass[BIQS_DIS] + self.bass[BIQS_C_L1];
            self.bass[BIQS_C_L1] = self.bass[BIQS_C_L2] - self.bass[BIQS_TEMP] * self.bass[BIQS_D1];
            self.bass[BIQS_C_L2] = self.bass[BIQS_OUT_L] * -self.bass[BIQS_DIS]
                - self.bass[BIQS_TEMP] * self.bass[BIQS_D2];
            self.bass[BIQS_OUT_L] = self.bass[BIQS_TEMP];
            self.bass[BIQS_DIS] = f64::abs(
                self.bass[BIQS_E0] * (1.0 + self.bass[BIQS_OUT_L] * self.bass[BIQS_NONLIN]),
            );
            if self.bass[BIQS_DIS] > 1.0 {
                self.bass[BIQS_DIS] = 1.0;
            }
            self.bass[BIQS_TEMP] =
                self.bass[BIQS_OUT_L] * self.bass[BIQS_DIS] + self.bass[BIQS_E_L1];
            self.bass[BIQS_E_L1] = self.bass[BIQS_E_L2] - self.bass[BIQS_TEMP] * self.bass[BIQS_F1];
            self.bass[BIQS_E_L2] = self.bass[BIQS_OUT_L] * -self.bass[BIQS_DIS]
                - self.bass[BIQS_TEMP] * self.bass[BIQS_F2];
            self.bass[BIQS_OUT_L] = self.bass[BIQS_TEMP];
            self.bass[BIQS_OUT_L] *= self.bass[BIQS_LEVEL];
            if self.bass[BIQS_LEVEL] > 1.0 {
                self.bass[BIQS_OUT_L] *= self.bass[BIQS_LEVEL];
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
            self.lmid[BIQS_OUT_R] = self.lmid[BIQS_TEMP];
            self.lmid[BIQS_OUT_R] *= self.lmid[BIQS_LEVEL];
            if self.lmid[BIQS_LEVEL] > 1.0 {
                self.lmid[BIQS_OUT_R] *= self.lmid[BIQS_LEVEL];
            }
            self.bass[BIQS_OUT_R] = input_sample_r * f64::abs(self.bass[BIQS_LEVEL]);
            self.bass[BIQS_DIS] = f64::abs(
                self.bass[BIQS_A0] * (1.0 + self.bass[BIQS_OUT_R] * self.bass[BIQS_NONLIN]),
            );
            if self.bass[BIQS_DIS] > 1.0 {
                self.bass[BIQS_DIS] = 1.0;
            }
            self.bass[BIQS_TEMP] =
                self.bass[BIQS_OUT_R] * self.bass[BIQS_DIS] + self.bass[BIQS_A_R1];
            self.bass[BIQS_A_R1] = self.bass[BIQS_A_R2] - self.bass[BIQS_TEMP] * self.bass[BIQS_B1];
            self.bass[BIQS_A_R2] = self.bass[BIQS_OUT_R] * -self.bass[BIQS_DIS]
                - self.bass[BIQS_TEMP] * self.bass[BIQS_B2];
            self.bass[BIQS_OUT_R] = self.bass[BIQS_TEMP];
            self.bass[BIQS_DIS] = f64::abs(
                self.bass[BIQS_C0] * (1.0 + self.bass[BIQS_OUT_R] * self.bass[BIQS_NONLIN]),
            );
            if self.bass[BIQS_DIS] > 1.0 {
                self.bass[BIQS_DIS] = 1.0;
            }
            self.bass[BIQS_TEMP] =
                self.bass[BIQS_OUT_R] * self.bass[BIQS_DIS] + self.bass[BIQS_C_R1];
            self.bass[BIQS_C_R1] = self.bass[BIQS_C_R2] - self.bass[BIQS_TEMP] * self.bass[BIQS_D1];
            self.bass[BIQS_C_R2] = self.bass[BIQS_OUT_R] * -self.bass[BIQS_DIS]
                - self.bass[BIQS_TEMP] * self.bass[BIQS_D2];
            self.bass[BIQS_OUT_R] = self.bass[BIQS_TEMP];
            self.bass[BIQS_DIS] = f64::abs(
                self.bass[BIQS_E0] * (1.0 + self.bass[BIQS_OUT_R] * self.bass[BIQS_NONLIN]),
            );
            if self.bass[BIQS_DIS] > 1.0 {
                self.bass[BIQS_DIS] = 1.0;
            }
            self.bass[BIQS_TEMP] =
                self.bass[BIQS_OUT_R] * self.bass[BIQS_DIS] + self.bass[BIQS_E_R1];
            self.bass[BIQS_E_R1] = self.bass[BIQS_E_R2] - self.bass[BIQS_TEMP] * self.bass[BIQS_F1];
            self.bass[BIQS_E_R2] = self.bass[BIQS_OUT_R] * -self.bass[BIQS_DIS]
                - self.bass[BIQS_TEMP] * self.bass[BIQS_F2];
            self.bass[BIQS_OUT_R] = self.bass[BIQS_TEMP];
            self.bass[BIQS_OUT_R] *= self.bass[BIQS_LEVEL];
            if self.bass[BIQS_LEVEL] > 1.0 {
                self.bass[BIQS_OUT_R] *= self.bass[BIQS_LEVEL];
            }
            let dry_sample_l: f64 = input_sample_l;
            self.air_[PV_SL4] = self.air_[PV_AL4] - self.air_[PV_AL3];
            self.air_[PV_SL3] = self.air_[PV_AL3] - self.air_[PV_AL2];
            self.air_[PV_SL2] = self.air_[PV_AL2] - self.air_[PV_AL1];
            self.air_[PV_SL1] = self.air_[PV_AL1] - input_sample_l;
            self.air_[ACC_SL3] = self.air_[PV_SL4] - self.air_[PV_SL3];
            self.air_[ACC_SL2] = self.air_[PV_SL3] - self.air_[PV_SL2];
            self.air_[ACC_SL1] = self.air_[PV_SL2] - self.air_[PV_SL1];
            self.air_[ACC2_SL2] = self.air_[ACC_SL3] - self.air_[ACC_SL2];
            self.air_[ACC2_SL1] = self.air_[ACC_SL2] - self.air_[ACC_SL1];
            self.air_[OUT_AL] = -(self.air_[PV_AL1] + self.air_[PV_SL3] + self.air_[ACC2_SL2]
                - (self.air_[ACC2_SL2] + self.air_[ACC2_SL1]) * 0.5);
            self.air_[GAIN_AL] *= 0.5;
            self.air_[GAIN_AL] += f64::abs(dry_sample_l - self.air_[OUT_AL]) * 0.5;
            if self.air_[GAIN_AL] > 0.3 * f64::sqrt(overallscale) {
                self.air_[GAIN_AL] = 0.3 * f64::sqrt(overallscale);
            }
            self.air_[PV_AL4] = self.air_[PV_AL3];
            self.air_[PV_AL3] = self.air_[PV_AL2];
            self.air_[PV_AL2] = self.air_[PV_AL1];
            self.air_[PV_AL1] = self.air_[GAIN_AL] * self.air_[OUT_AL] + dry_sample_l;
            let mut fire_l: f64 = dry_sample_l
                - (self.air_[OUT_AL] * 0.5 + dry_sample_l * (0.457 - 0.017 * overallscale));
            temp = (fire_l + self.air_[GNDAVG_L]) * 0.5;
            self.air_[GNDAVG_L] = fire_l;
            fire_l = temp;
            let mut air_l: f64 = (dry_sample_l - fire_l) * air_gain;
            input_sample_l = fire_l;
            let dry_sample_r: f64 = input_sample_r;
            self.air_[PV_SR4] = self.air_[PV_AR4] - self.air_[PV_AR3];
            self.air_[PV_SR3] = self.air_[PV_AR3] - self.air_[PV_AR2];
            self.air_[PV_SR2] = self.air_[PV_AR2] - self.air_[PV_AR1];
            self.air_[PV_SR1] = self.air_[PV_AR1] - input_sample_r;
            self.air_[ACC_SR3] = self.air_[PV_SR4] - self.air_[PV_SR3];
            self.air_[ACC_SR2] = self.air_[PV_SR3] - self.air_[PV_SR2];
            self.air_[ACC_SR1] = self.air_[PV_SR2] - self.air_[PV_SR1];
            self.air_[ACC2_SR2] = self.air_[ACC_SR3] - self.air_[ACC_SR2];
            self.air_[ACC2_SR1] = self.air_[ACC_SR2] - self.air_[ACC_SR1];
            self.air_[OUT_AR] = -(self.air_[PV_AR1] + self.air_[PV_SR3] + self.air_[ACC2_SR2]
                - (self.air_[ACC2_SR2] + self.air_[ACC2_SR1]) * 0.5);
            self.air_[GAIN_AR] *= 0.5;
            self.air_[GAIN_AR] += f64::abs(dry_sample_r - self.air_[OUT_AR]) * 0.5;
            if self.air_[GAIN_AR] > 0.3 * f64::sqrt(overallscale) {
                self.air_[GAIN_AR] = 0.3 * f64::sqrt(overallscale);
            }
            self.air_[PV_AR4] = self.air_[PV_AR3];
            self.air_[PV_AR3] = self.air_[PV_AR2];
            self.air_[PV_AR2] = self.air_[PV_AR1];
            self.air_[PV_AR1] = self.air_[GAIN_AR] * self.air_[OUT_AR] + dry_sample_r;
            let mut fire_r: f64 = dry_sample_r
                - (self.air_[OUT_AR] * 0.5 + dry_sample_r * (0.457 - 0.017 * overallscale));
            temp = (fire_r + self.air_[GNDAVG_R]) * 0.5;
            self.air_[GNDAVG_R] = fire_r;
            fire_r = temp;
            let mut air_r: f64 = (dry_sample_r - fire_r) * air_gain;
            input_sample_r = fire_r;
            temp = {
                input_sample_l = input_sample_l * (1.0 - kalman_range) * 0.777;
                input_sample_l
            };
            input_sample_l *= 1.0 - kalman_range;
            self.kal[PREV_SLEW_L3] += self.kal[PREV_SAMP_L3] - self.kal[PREV_SAMP_L2];
            self.kal[PREV_SLEW_L3] *= 0.5;
            self.kal[PREV_SLEW_L2] += self.kal[PREV_SAMP_L2] - self.kal[PREV_SAMP_L1];
            self.kal[PREV_SLEW_L2] *= 0.5;
            self.kal[PREV_SLEW_L1] += self.kal[PREV_SAMP_L1] - input_sample_l;
            self.kal[PREV_SLEW_L1] *= 0.5;
            self.kal[ACC_SLEW_L2] += self.kal[PREV_SLEW_L3] - self.kal[PREV_SLEW_L2];
            self.kal[ACC_SLEW_L2] *= 0.5;
            self.kal[ACC_SLEW_L1] += self.kal[PREV_SLEW_L2] - self.kal[PREV_SLEW_L1];
            self.kal[ACC_SLEW_L1] *= 0.5;
            self.kal[ACC_SLEW_L3] += self.kal[ACC_SLEW_L2] - self.kal[ACC_SLEW_L1];
            self.kal[ACC_SLEW_L3] *= 0.5;
            self.kal[KAL_OUT_L] +=
                self.kal[PREV_SAMP_L1] + self.kal[PREV_SLEW_L2] + self.kal[ACC_SLEW_L3];
            self.kal[KAL_OUT_L] *= 0.5;
            self.kal[KAL_GAIN_L] += f64::abs(temp - self.kal[KAL_OUT_L]) * kalman_range * 8.0;
            self.kal[KAL_GAIN_L] *= 0.5;
            if self.kal[KAL_GAIN_L] > kalman_range * 0.5 {
                self.kal[KAL_GAIN_L] = kalman_range * 0.5;
            }
            self.kal[KAL_OUT_L] += temp * (1.0 - (0.68 + kalman_range * 0.157));
            self.kal[PREV_SAMP_L3] = self.kal[PREV_SAMP_L2];
            self.kal[PREV_SAMP_L2] = self.kal[PREV_SAMP_L1];
            self.kal[PREV_SAMP_L1] =
                self.kal[KAL_GAIN_L] * self.kal[KAL_OUT_L] + (1.0 - self.kal[KAL_GAIN_L]) * temp;
            self.kal[PREV_SAMP_L1] = self.kal[PREV_SAMP_L1].clamp(-1.0, 1.0);
            let mut stone_l: f64 = self.kal[KAL_OUT_L] * 0.777;
            fire_l -= stone_l;
            temp = {
                input_sample_r = input_sample_r * (1.0 - kalman_range) * 0.777;
                input_sample_r
            };
            input_sample_r *= 1.0 - kalman_range;
            self.kal[PREV_SLEW_R3] += self.kal[PREV_SAMP_R3] - self.kal[PREV_SAMP_R2];
            self.kal[PREV_SLEW_R3] *= 0.5;
            self.kal[PREV_SLEW_R2] += self.kal[PREV_SAMP_R2] - self.kal[PREV_SAMP_R1];
            self.kal[PREV_SLEW_R2] *= 0.5;
            self.kal[PREV_SLEW_R1] += self.kal[PREV_SAMP_R1] - input_sample_r;
            self.kal[PREV_SLEW_R1] *= 0.5;
            self.kal[ACC_SLEW_R2] += self.kal[PREV_SLEW_R3] - self.kal[PREV_SLEW_R2];
            self.kal[ACC_SLEW_R2] *= 0.5;
            self.kal[ACC_SLEW_R1] += self.kal[PREV_SLEW_R2] - self.kal[PREV_SLEW_R1];
            self.kal[ACC_SLEW_R1] *= 0.5;
            self.kal[ACC_SLEW_R3] += self.kal[ACC_SLEW_R2] - self.kal[ACC_SLEW_R1];
            self.kal[ACC_SLEW_R3] *= 0.5;
            self.kal[KAL_OUT_R] +=
                self.kal[PREV_SAMP_R1] + self.kal[PREV_SLEW_R2] + self.kal[ACC_SLEW_R3];
            self.kal[KAL_OUT_R] *= 0.5;
            self.kal[KAL_GAIN_R] += f64::abs(temp - self.kal[KAL_OUT_R]) * kalman_range * 8.0;
            self.kal[KAL_GAIN_R] *= 0.5;
            if self.kal[KAL_GAIN_R] > kalman_range * 0.5 {
                self.kal[KAL_GAIN_R] = kalman_range * 0.5;
            }
            self.kal[KAL_OUT_R] += temp * (1.0 - (0.68 + kalman_range * 0.157));
            self.kal[PREV_SAMP_R3] = self.kal[PREV_SAMP_R2];
            self.kal[PREV_SAMP_R2] = self.kal[PREV_SAMP_R1];
            self.kal[PREV_SAMP_R1] =
                self.kal[KAL_GAIN_R] * self.kal[KAL_OUT_R] + (1.0 - self.kal[KAL_GAIN_R]) * temp;
            self.kal[PREV_SAMP_R1] = self.kal[PREV_SAMP_R1].clamp(-1.0, 1.0);
            let mut stone_r: f64 = self.kal[KAL_OUT_R] * 0.777;
            fire_r -= stone_r;
            if f64::abs(fire_l) > comp_f_thresh {
                self.fire_comp_l -= self.fire_comp_l * comp_f_attack;
                self.fire_comp_l += comp_f_thresh / f64::abs(fire_l) * comp_f_attack;
            } else {
                self.fire_comp_l = self.fire_comp_l * (1.0 - comp_f_release) + comp_f_release;
            }
            if f64::abs(fire_r) > comp_f_thresh {
                self.fire_comp_r -= self.fire_comp_r * comp_f_attack;
                self.fire_comp_r += comp_f_thresh / f64::abs(fire_r) * comp_f_attack;
            } else {
                self.fire_comp_r = self.fire_comp_r * (1.0 - comp_f_release) + comp_f_release;
            }
            if self.fire_comp_l > self.fire_comp_r {
                self.fire_comp_l -= self.fire_comp_l * comp_f_attack;
            }
            if self.fire_comp_r > self.fire_comp_l {
                self.fire_comp_r -= self.fire_comp_r * comp_f_attack;
            }
            if f64::abs(fire_l) > gate_f_thresh || f64::abs(fire_r) > gate_f_thresh {
                self.fire_gate = gate_f_sustain;
            } else {
                self.fire_gate *= 1.0 - gate_f_release;
            }
            if self.fire_gate < 0.0 {
                self.fire_gate = 0.0;
            }
            self.fire_comp_l = self.fire_comp_l.clamp(0.0, 1.0);
            self.fire_comp_r = self.fire_comp_r.clamp(0.0, 1.0);
            fire_l *= (1.0 - comp_f_ratio) * fire_pad + self.fire_comp_l * comp_f_ratio * fire_gain;
            fire_r *= (1.0 - comp_f_ratio) * fire_pad + self.fire_comp_r * comp_f_ratio * fire_gain;
            if self.fire_gate < std::f64::consts::FRAC_PI_2 {
                temp = 1.0 - gate_f_ratio + f64::sin(self.fire_gate) * gate_f_ratio;
                air_l *= temp;
                air_r *= temp;
                fire_l *= temp;
                fire_r *= temp;
                self.high[BIQS_OUT_L] *= temp;
                self.high[BIQS_OUT_R] *= temp;
                self.hmid[BIQS_OUT_L] *= temp;
                self.hmid[BIQS_OUT_R] *= temp;
            }
            if f64::abs(stone_l) > comp_s_thresh {
                self.stone_comp_l -= self.stone_comp_l * comp_s_attack;
                self.stone_comp_l += comp_s_thresh / f64::abs(stone_l) * comp_s_attack;
            } else {
                self.stone_comp_l = self.stone_comp_l * (1.0 - comp_s_release) + comp_s_release;
            }
            if f64::abs(stone_r) > comp_s_thresh {
                self.stone_comp_r -= self.stone_comp_r * comp_s_attack;
                self.stone_comp_r += comp_s_thresh / f64::abs(stone_r) * comp_s_attack;
            } else {
                self.stone_comp_r = self.stone_comp_r * (1.0 - comp_s_release) + comp_s_release;
            }
            if self.stone_comp_l > self.stone_comp_r {
                self.stone_comp_l -= self.stone_comp_l * comp_s_attack;
            }
            if self.stone_comp_r > self.stone_comp_l {
                self.stone_comp_r -= self.stone_comp_r * comp_s_attack;
            }
            if f64::abs(stone_l) > gate_s_thresh || f64::abs(stone_r) > gate_s_thresh {
                self.stone_gate = gate_s_sustain;
            } else {
                self.stone_gate *= 1.0 - gate_s_release;
            }
            if self.stone_gate < 0.0 {
                self.stone_gate = 0.0;
            }
            self.stone_comp_l = self.stone_comp_l.clamp(0.0, 1.0);
            self.stone_comp_r = self.stone_comp_r.clamp(0.0, 1.0);
            stone_l *=
                (1.0 - comp_s_ratio) * stone_pad + self.stone_comp_l * comp_s_ratio * stone_gain;
            stone_r *=
                (1.0 - comp_s_ratio) * stone_pad + self.stone_comp_r * comp_s_ratio * stone_gain;
            if self.stone_gate < std::f64::consts::FRAC_PI_2 {
                temp = 1.0 - gate_s_ratio + f64::sin(self.stone_gate) * gate_s_ratio;
                stone_l *= temp;
                stone_r *= temp;
                self.lmid[BIQS_OUT_L] *= temp;
                self.lmid[BIQS_OUT_R] *= temp;
                self.bass[BIQS_OUT_L] *= temp;
                self.bass[BIQS_OUT_R] *= temp;
            }
            input_sample_l = stone_l + fire_l + air_l;
            input_sample_r = stone_r + fire_r + air_r;
            if highpass_engage {
                self.highpass[HILP_TEMP] =
                    input_sample_l * self.highpass[HILP_C0] + self.highpass[HILP_C_L1];
                self.highpass[HILP_C_L1] = input_sample_l * self.highpass[HILP_C1]
                    - self.highpass[HILP_TEMP] * self.highpass[HILP_D1]
                    + self.highpass[HILP_C_L2];
                self.highpass[HILP_C_L2] = input_sample_l * self.highpass[HILP_C0]
                    - self.highpass[HILP_TEMP] * self.highpass[HILP_D2];
                crate::biquad::bound_history::<16>(&mut self.highpass, HILP_C_L1);
                input_sample_l = self.highpass[HILP_TEMP];
                self.highpass[HILP_TEMP] =
                    input_sample_r * self.highpass[HILP_C0] + self.highpass[HILP_C_R1];
                self.highpass[HILP_C_R1] = input_sample_r * self.highpass[HILP_C1]
                    - self.highpass[HILP_TEMP] * self.highpass[HILP_D1]
                    + self.highpass[HILP_C_R2];
                self.highpass[HILP_C_R2] = input_sample_r * self.highpass[HILP_C0]
                    - self.highpass[HILP_TEMP] * self.highpass[HILP_D2];
                crate::biquad::bound_history::<16>(&mut self.highpass, HILP_C_R1);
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
                crate::biquad::bound_history::<16>(&mut self.lowpass, HILP_C_L1);
                input_sample_l = self.lowpass[HILP_TEMP];
                self.lowpass[HILP_TEMP] =
                    input_sample_r * self.lowpass[HILP_C0] + self.lowpass[HILP_C_R1];
                self.lowpass[HILP_C_R1] = input_sample_r * self.lowpass[HILP_C1]
                    - self.lowpass[HILP_TEMP] * self.lowpass[HILP_D1]
                    + self.lowpass[HILP_C_R2];
                self.lowpass[HILP_C_R2] = input_sample_r * self.lowpass[HILP_C0]
                    - self.lowpass[HILP_TEMP] * self.lowpass[HILP_D2];
                crate::biquad::bound_history::<16>(&mut self.lowpass, HILP_C_R1);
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
            input_sample_l += self.high[BIQS_OUT_L]
                + self.hmid[BIQS_OUT_L]
                + self.lmid[BIQS_OUT_L]
                + self.bass[BIQS_OUT_L];
            input_sample_r += self.high[BIQS_OUT_R]
                + self.hmid[BIQS_OUT_R]
                + self.lmid[BIQS_OUT_R]
                + self.bass[BIQS_OUT_R];
            input_sample_l = input_sample_l * gain_l * gain;
            input_sample_r = input_sample_r * gain_r * gain;
            input_sample_l *= topd_b;
            input_sample_l = input_sample_l.clamp(-0.222, 0.222);
            self.d_ba_l[self.d_ba_xl as usize] = input_sample_l;
            self.d_ba_pos_l *= 0.5;
            self.d_ba_pos_l += f64::abs(input_sample_l * (input_sample_l * 0.25 - 0.5) * 0.5);
            let mut d_bdly: i32 = f64::floor(self.d_ba_pos_l * f64::from(DSC_BUF)) as i32;
            let mut d_bi: f64 = self.d_ba_pos_l * f64::from(DSC_BUF) - f64::from(d_bdly);
            input_sample_l =
                self.d_ba_l[(self.d_ba_xl - d_bdly).rem_euclid(DSC_BUF) as usize] * (1.0 - d_bi);
            d_bdly += 1;
            input_sample_l +=
                self.d_ba_l[(self.d_ba_xl - d_bdly).rem_euclid(DSC_BUF) as usize] * d_bi;
            self.d_ba_xl += 1;
            if self.d_ba_xl < 0 || self.d_ba_xl >= DSC_BUF {
                self.d_ba_xl = 0;
            }
            input_sample_l /= topd_b;
            input_sample_r *= topd_b;
            input_sample_r = input_sample_r.clamp(-0.222, 0.222);
            self.d_ba_r[self.d_ba_xr as usize] = input_sample_r;
            self.d_ba_pos_r *= 0.5;
            self.d_ba_pos_r += f64::abs(input_sample_r * (input_sample_r * 0.25 - 0.5) * 0.5);
            d_bdly = f64::floor(self.d_ba_pos_r * f64::from(DSC_BUF)) as i32;
            d_bi = self.d_ba_pos_r * f64::from(DSC_BUF) - f64::from(d_bdly);
            input_sample_r =
                self.d_ba_r[(self.d_ba_xr - d_bdly).rem_euclid(DSC_BUF) as usize] * (1.0 - d_bi);
            d_bdly += 1;
            input_sample_r +=
                self.d_ba_r[(self.d_ba_xr - d_bdly).rem_euclid(DSC_BUF) as usize] * d_bi;
            self.d_ba_xr += 1;
            if self.d_ba_xr < 0 || self.d_ba_xr >= DSC_BUF {
                self.d_ba_xr = 0;
            }
            input_sample_r /= topd_b;
            if highpass_engage {
                self.highpass[HILP_TEMP] =
                    input_sample_l * self.highpass[HILP_E0] + self.highpass[HILP_E_L1];
                self.highpass[HILP_E_L1] = input_sample_l * self.highpass[HILP_E1]
                    - self.highpass[HILP_TEMP] * self.highpass[HILP_F1]
                    + self.highpass[HILP_E_L2];
                self.highpass[HILP_E_L2] = input_sample_l * self.highpass[HILP_E0]
                    - self.highpass[HILP_TEMP] * self.highpass[HILP_F2];
                crate::biquad::bound_history::<16>(&mut self.highpass, HILP_E_L1);
                input_sample_l = self.highpass[HILP_TEMP];
                self.highpass[HILP_TEMP] =
                    input_sample_r * self.highpass[HILP_E0] + self.highpass[HILP_E_R1];
                self.highpass[HILP_E_R1] = input_sample_r * self.highpass[HILP_E1]
                    - self.highpass[HILP_TEMP] * self.highpass[HILP_F1]
                    + self.highpass[HILP_E_R2];
                self.highpass[HILP_E_R2] = input_sample_r * self.highpass[HILP_E0]
                    - self.highpass[HILP_TEMP] * self.highpass[HILP_F2];
                crate::biquad::bound_history::<16>(&mut self.highpass, HILP_E_R1);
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
                crate::biquad::bound_history::<16>(&mut self.lowpass, HILP_E_L1);
                input_sample_l = self.lowpass[HILP_TEMP];
                self.lowpass[HILP_TEMP] =
                    input_sample_r * self.lowpass[HILP_E0] + self.lowpass[HILP_E_R1];
                self.lowpass[HILP_E_R1] = input_sample_r * self.lowpass[HILP_E1]
                    - self.lowpass[HILP_TEMP] * self.lowpass[HILP_F1]
                    + self.lowpass[HILP_E_R2];
                self.lowpass[HILP_E_R2] = input_sample_r * self.lowpass[HILP_E0]
                    - self.lowpass[HILP_TEMP] * self.lowpass[HILP_F2];
                crate::biquad::bound_history::<16>(&mut self.lowpass, HILP_E_R1);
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
            let mut expon: i32;
            expon = crate::noise::exponent(if precision.is_single() {
                f64::from(input_sample_l as f32)
            } else {
                input_sample_l
            });
            crate::noise::xorshift(&mut self.noise.left);
            input_sample_l += (f64::from(self.noise.left) - 2147483647.0)
                * (if precision.is_single() {
                    5.5e-36
                } else {
                    1.1e-44
                })
                * f64::powf(2.0, f64::from(expon + 62));
            expon = crate::noise::exponent(if precision.is_single() {
                f64::from(input_sample_r as f32)
            } else {
                input_sample_r
            });
            crate::noise::xorshift(&mut self.noise.right);
            input_sample_r += (f64::from(self.noise.right) - 2147483647.0)
                * (if precision.is_single() {
                    5.5e-36
                } else {
                    1.1e-44
                })
                * f64::powf(2.0, f64::from(expon + 62));
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
