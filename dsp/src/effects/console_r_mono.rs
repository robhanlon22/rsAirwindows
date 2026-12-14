//! ConsoleRMono · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::mono::<State, _>(
    "ConsoleRMono",
    "rscnrm",
    &[
        Parameter::new("Cha/Bus", 0.0),
        Parameter::new("Smooth", 0.5),
        Parameter::new("Highpas", 0.0),
        Parameter::new("Drive", 0.1),
        Parameter::new("Comp", 0.0),
        Parameter::new("Attack", 0.382),
        Parameter::new("Release", 0.618),
        Parameter::new("High", 0.0),
        Parameter::new("HighF", 0.5),
        Parameter::new("HighQ", 0.5),
        Parameter::new("Mid", 0.0),
        Parameter::new("MidF", 0.5),
        Parameter::new("MidQ", 0.5),
        Parameter::new("Low", 0.0),
        Parameter::new("LowF", 0.5),
        Parameter::new("LowQ", 0.5),
        Parameter::new("Fader", 1.0),
    ],
);

const BEZIER_RETRO_B_A: usize = 0;
const BEZIER_RETRO_B_B: usize = 1;
const BEZIER_RETRO_B_C: usize = 2;
const BEZIER_RETRO_B: usize = 3;
const BEZIER_HIGH_A: usize = 4;
const BEZIER_HIGH_B: usize = 5;
const BEZIER_HIGH_C: usize = 6;
const BEZIER_HIGH: usize = 7;
const BEZIER_HMID_A: usize = 8;
const BEZIER_HMID_B: usize = 9;
const BEZIER_HMID_C: usize = 10;
const BEZIER_HMID: usize = 11;
const BEZIER_LOW_A: usize = 12;
const BEZIER_LOW_B: usize = 13;
const BEZIER_LOW_C: usize = 14;
const BEZIER_LOW: usize = 15;
const BEZIER_MBP_PAD_A: usize = 16;
const BEZIER_MBP_PAD_B: usize = 17;
const BEZIER_MBP_PAD_C: usize = 18;
const BEZIER_MBP_PAD: usize = 19;
const BEZIER_HIGH_F_A: usize = 20;
const BEZIER_HIGH_F_B: usize = 21;
const BEZIER_HIGH_F_C: usize = 22;
const BEZIER_HIGH_F: usize = 23;
const BEZIER_MID_F_A: usize = 24;
const BEZIER_MID_F_B: usize = 25;
const BEZIER_MID_F_C: usize = 26;
const BEZIER_MID_F: usize = 27;
const BEZIER_LOW_F_A: usize = 28;
const BEZIER_LOW_F_B: usize = 29;
const BEZIER_LOW_F_C: usize = 30;
const BEZIER_LOW_F: usize = 31;
const BEZIER_HIGH_Q_A: usize = 32;
const BEZIER_HIGH_Q_B: usize = 33;
const BEZIER_HIGH_Q_C: usize = 34;
const BEZIER_HIGH_Q: usize = 35;
const BEZIER_MID_Q_A: usize = 36;
const BEZIER_MID_Q_B: usize = 37;
const BEZIER_MID_Q_C: usize = 38;
const BEZIER_MID_Q: usize = 39;
const BEZIER_LOW_Q_A: usize = 40;
const BEZIER_LOW_Q_B: usize = 41;
const BEZIER_LOW_Q_C: usize = 42;
const BEZIER_LOW_Q: usize = 43;
const BEZIER_THRESH_A: usize = 44;
const BEZIER_THRESH_B: usize = 45;
const BEZIER_THRESH_C: usize = 46;
const BEZIER_THRESH: usize = 47;
const BEZIER_RATIO_A: usize = 48;
const BEZIER_RATIO_B: usize = 49;
const BEZIER_RATIO_C: usize = 50;
const BEZIER_RATIO: usize = 51;
const BEZIER_MORE_A: usize = 52;
const BEZIER_MORE_B: usize = 53;
const BEZIER_MORE_C: usize = 54;
const BEZIER_MORE: usize = 55;
const BEZIER_GAIN_L_A: usize = 56;
const BEZIER_GAIN_L_B: usize = 57;
const BEZIER_GAIN_L_C: usize = 58;
const BEZIER_GAIN_L: usize = 59;
const BEZIER_CYCLE: usize = 60;
const BEZ_A: usize = 0;
const BEZ_B: usize = 1;
const BEZ_C: usize = 2;
const BEZ_CTRL: usize = 3;
const BEZ_CYCLE: usize = 4;
const BEZ_MIN: usize = 5;
const BEZ_COMP: usize = 6;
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
const BIP_DRB_LA: usize = 0;
const BIP_DRB_LB: usize = 1;
const BIP_DRB_LC: usize = 2;
const BIP_DRB_LD: usize = 3;
const BIP_PRB_LA: usize = 4;
const BIP_PRB_LB: usize = 5;
const BIP_PRB_LC: usize = 6;
const BIP_PRB_LD: usize = 7;
const BIP_DV_AA: usize = 8;
const BIP_DV_AB: usize = 9;
const BIP_DV_AC: usize = 10;
const BIP_DV_AD: usize = 11;
const BIP_PV_AA: usize = 12;
const BIP_PV_AB: usize = 13;
const BIP_PV_AC: usize = 14;
const BIP_PV_AD: usize = 15;
const BIP_DV_LA: usize = 16;
const BIP_DV_LB: usize = 17;
const BIP_DV_LC: usize = 18;
const BIP_DV_LD: usize = 19;
const BIP_PV_LA: usize = 20;
const BIP_PV_LB: usize = 21;
const BIP_PV_LC: usize = 22;
const BIP_PV_LD: usize = 23;
#[derive(Debug)]
struct State {
    bezier: [f64; 61],
    rb_sample_l: f64,
    bez_comp_: [f64; 7],
    mbp: [f64; 19],
    bip: [f64; 24],
    bip_delta: f64,
    fpd_l: u32,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            bezier: [0.0; 61],
            rb_sample_l: 0.0,
            bez_comp_: [0.0; 7],
            mbp: [0.0; 19],
            bip: [0.0; 24],
            bip_delta: 0.0,
            fpd_l: 123456789,
        };
        state.bezier[BEZIER_THRESH] = {
            state.bezier[BEZIER_THRESH_A] = {
                state.bezier[BEZIER_THRESH_B] = {
                    state.bezier[BEZIER_THRESH_C] = 2.0;
                    state.bezier[BEZIER_THRESH_C]
                };
                state.bezier[BEZIER_THRESH_B]
            };
            state.bezier[BEZIER_THRESH_A]
        };
        state.bezier[BEZIER_HIGH_F] = {
            state.bezier[BEZIER_HIGH_F_A] = {
                state.bezier[BEZIER_HIGH_F_B] = {
                    state.bezier[BEZIER_HIGH_F_C] = 0.75;
                    state.bezier[BEZIER_HIGH_F_C]
                };
                state.bezier[BEZIER_HIGH_F_B]
            };
            state.bezier[BEZIER_HIGH_F_A]
        };
        state.bezier[BEZIER_HIGH_Q] = {
            state.bezier[BEZIER_HIGH_Q_A] = {
                state.bezier[BEZIER_HIGH_Q_B] = {
                    state.bezier[BEZIER_HIGH_Q_C] = 0.25;
                    state.bezier[BEZIER_HIGH_Q_C]
                };
                state.bezier[BEZIER_HIGH_Q_B]
            };
            state.bezier[BEZIER_HIGH_Q_A]
        };
        state.bezier[BEZIER_MID_F] = {
            state.bezier[BEZIER_MID_F_A] = {
                state.bezier[BEZIER_MID_F_B] = {
                    state.bezier[BEZIER_MID_F_C] = 0.025;
                    state.bezier[BEZIER_MID_F_C]
                };
                state.bezier[BEZIER_MID_F_B]
            };
            state.bezier[BEZIER_MID_F_A]
        };
        state.bezier[BEZIER_MID_Q] = {
            state.bezier[BEZIER_MID_Q_A] = {
                state.bezier[BEZIER_MID_Q_B] = {
                    state.bezier[BEZIER_MID_Q_C] = 0.25;
                    state.bezier[BEZIER_MID_Q_C]
                };
                state.bezier[BEZIER_MID_Q_B]
            };
            state.bezier[BEZIER_MID_Q_A]
        };
        state.bezier[BEZIER_LOW_F] = {
            state.bezier[BEZIER_LOW_F_A] = {
                state.bezier[BEZIER_LOW_F_B] = {
                    state.bezier[BEZIER_LOW_F_C] = 5e-05;
                    state.bezier[BEZIER_LOW_F_C]
                };
                state.bezier[BEZIER_LOW_F_B]
            };
            state.bezier[BEZIER_LOW_F_A]
        };
        state.bezier[BEZIER_LOW_Q] = {
            state.bezier[BEZIER_LOW_Q_A] = {
                state.bezier[BEZIER_LOW_Q_B] = {
                    state.bezier[BEZIER_LOW_Q_C] = 0.25;
                    state.bezier[BEZIER_LOW_Q_C]
                };
                state.bezier[BEZIER_LOW_Q_B]
            };
            state.bezier[BEZIER_LOW_Q_A]
        };
        state.bezier[BEZIER_MBP_PAD] = {
            state.bezier[BEZIER_MBP_PAD_A] = {
                state.bezier[BEZIER_MBP_PAD_B] = {
                    state.bezier[BEZIER_MBP_PAD_C] = 1.0;
                    state.bezier[BEZIER_MBP_PAD_C]
                };
                state.bezier[BEZIER_MBP_PAD_B]
            };
            state.bezier[BEZIER_MBP_PAD_A]
        };
        state
    }
}

impl Kernel<17> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 17],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_cha_bus, control_smooth, control_highpas, control_drive, control_comp, control_attack, control_release, control_high, control_high_f, control_high_q, control_mid, control_mid_f, control_mid_q, control_low, control_low_f, control_low_q, control_fader] =
            params;
        let mut highest_sample: f64 = 0.0;
        for (&prescan_l, &_prescan_r) in left.iter().zip(right.iter()) {
            if highest_sample < f64::abs(prescan_l) {
                highest_sample = f64::abs(prescan_l);
            }
        }
        let mut overallscale: f64 = 1.0;
        overallscale /= 48000.0;
        overallscale *= sample_rate;
        let oversample: bool = overallscale < 1.2;
        let mut bezier_rez: f64 = f64::max(
            f64::powf((1.0 - f64::from(control_smooth)) * 0.25, 3.0) / overallscale,
            1e-05,
        );
        let mut stepped: i32 = 999999;
        if bezier_rez > 1e-06 {
            stepped = (1.0 / bezier_rez) as i32;
        }
        bezier_rez = 0.99999999 / f64::from(stepped);
        let bezier_trim: f64 = 1.0 - bezier_rez * (f64::from(stepped) / (f64::from(stepped) + 1.0));
        let mut bez_rez: f64 = f64::max(
            f64::powf((1.0 - f64::from(control_attack)) * 0.4, 4.0) / overallscale,
            0.0001,
        );
        bez_rez /= 2.0 / f64::powf(overallscale, 0.5 - (overallscale - 1.0) * 0.0375);
        stepped = 999999;
        if bez_rez > 1e-06 {
            stepped = (1.0 / bez_rez) as i32;
        }
        bez_rez = 0.99999999 / f64::from(stepped);
        let bez_trim: f64 = 1.0 - bez_rez * (f64::from(stepped) / (f64::from(stepped) + 1.0));
        let mut slo_rez: f64 = f64::max(
            f64::powf((1.0 - f64::from(control_release)) * 0.4, 4.0) / overallscale,
            1e-05,
        );
        slo_rez /= 2.0 / f64::powf(overallscale, 0.5 - (overallscale - 1.0) * 0.0375);
        let plugin_mode = f64::from(control_cha_bus);
        for (left_sample, _right_sample) in left.iter_mut().zip(right) {
            let mut input_sample_l: f64 = crate::noise::denormal(*left_sample, self.fpd_l);
            if plugin_mode > 0.5 {
                let dry_l: f64 = input_sample_l;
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
                // Bus input and channel output share the difference history.
                // Keep post-EQ overload out of the next mode's input correction.
                self.bip[BIP_DV_LA] = (dry_l - input_sample_l).clamp(-1.0, 1.0);
                self.bip[BIP_DV_LB] = self.bip[BIP_PV_LA] - self.bip[BIP_DV_LA];
                self.bip[BIP_PV_LA] = self.bip[BIP_DV_LA];
                self.bip[BIP_DV_LC] = self.bip[BIP_PV_LB] - self.bip[BIP_DV_LB];
                self.bip[BIP_PV_LB] = self.bip[BIP_DV_LB];
                self.bip[BIP_DV_LD] = self.bip[BIP_PV_LC] - self.bip[BIP_DV_LC];
                self.bip[BIP_PV_LC] = self.bip[BIP_DV_LC];
                let bip_dv_e: f64 = self.bip[BIP_PV_LD] - self.bip[BIP_DV_LD];
                self.bip[BIP_PV_LD] = self.bip[BIP_DV_LD];
                input_sample_l *= 1.0
                    + f64::abs(self.bip[BIP_DV_LC]) * 0.0618
                    + f64::abs(self.bip[BIP_DV_LD]) * -0.05982
                    + f64::abs(bip_dv_e) * 0.0206;
                if plugin_mode < f64::from(1.0f32) {
                    input_sample_l = dry_l * (1.0 - (plugin_mode - 0.5) * 2.0)
                        + input_sample_l * ((plugin_mode - 0.5) * 2.0);
                }
            }
            self.bezier[BEZIER_CYCLE] += bezier_rez;
            if self.bezier[BEZIER_CYCLE] > bezier_trim {
                self.bezier[BEZIER_CYCLE] = 0.0;
                self.bezier[BEZIER_RETRO_B_C] = self.bezier[BEZIER_RETRO_B_B];
                self.bezier[BEZIER_RETRO_B_B] = self.bezier[BEZIER_RETRO_B_A];
                self.bezier[BEZIER_HIGH_C] = self.bezier[BEZIER_HIGH_B];
                self.bezier[BEZIER_HIGH_B] = self.bezier[BEZIER_HIGH_A];
                self.bezier[BEZIER_HMID_C] = self.bezier[BEZIER_HMID_B];
                self.bezier[BEZIER_HMID_B] = self.bezier[BEZIER_HMID_A];
                self.bezier[BEZIER_LOW_C] = self.bezier[BEZIER_LOW_B];
                self.bezier[BEZIER_LOW_B] = self.bezier[BEZIER_LOW_A];
                self.bezier[BEZIER_MBP_PAD_C] = self.bezier[BEZIER_MBP_PAD_B];
                self.bezier[BEZIER_MBP_PAD_B] = self.bezier[BEZIER_MBP_PAD_A];
                self.bezier[BEZIER_HIGH_F_C] = self.bezier[BEZIER_HIGH_F_B];
                self.bezier[BEZIER_HIGH_F_B] = self.bezier[BEZIER_HIGH_F_A];
                self.bezier[BEZIER_MID_F_C] = self.bezier[BEZIER_MID_F_B];
                self.bezier[BEZIER_MID_F_B] = self.bezier[BEZIER_MID_F_A];
                self.bezier[BEZIER_LOW_F_C] = self.bezier[BEZIER_LOW_F_B];
                self.bezier[BEZIER_LOW_F_B] = self.bezier[BEZIER_LOW_F_A];
                self.bezier[BEZIER_HIGH_Q_C] = self.bezier[BEZIER_HIGH_Q_B];
                self.bezier[BEZIER_HIGH_Q_B] = self.bezier[BEZIER_HIGH_Q_A];
                self.bezier[BEZIER_MID_Q_C] = self.bezier[BEZIER_MID_Q_B];
                self.bezier[BEZIER_MID_Q_B] = self.bezier[BEZIER_MID_Q_A];
                self.bezier[BEZIER_LOW_Q_C] = self.bezier[BEZIER_LOW_Q_B];
                self.bezier[BEZIER_LOW_Q_B] = self.bezier[BEZIER_LOW_Q_A];
                self.bezier[BEZIER_THRESH_C] = self.bezier[BEZIER_THRESH_B];
                self.bezier[BEZIER_THRESH_B] = self.bezier[BEZIER_THRESH_A];
                self.bezier[BEZIER_RATIO_C] = self.bezier[BEZIER_RATIO_B];
                self.bezier[BEZIER_RATIO_B] = self.bezier[BEZIER_RATIO_A];
                self.bezier[BEZIER_MORE_C] = self.bezier[BEZIER_MORE_B];
                self.bezier[BEZIER_MORE_B] = self.bezier[BEZIER_MORE_A];
                self.bezier[BEZIER_GAIN_L_C] = self.bezier[BEZIER_GAIN_L_B];
                self.bezier[BEZIER_GAIN_L_B] = self.bezier[BEZIER_GAIN_L_A];
                self.bezier[BEZIER_RETRO_B_A] =
                    f64::powf(f64::from(control_highpas) * 0.5, 2.0) / overallscale;
                self.bezier[BEZIER_HIGH_A] = f64::from(control_high);
                self.bezier[BEZIER_HIGH_F_A] =
                    f64::powf(f64::from(control_high_f) + 0.618, 2.0) / overallscale;
                self.bezier[BEZIER_HIGH_Q_A] = 0.51
                    - f64::from(control_high_q)
                        * (self.bezier[BEZIER_HIGH_A] * 0.125 + 0.875)
                        * 0.5;
                if self.bezier[BEZIER_HIGH_A] > 0.0 {
                    self.bezier[BEZIER_HIGH_A] = f64::sqrt(
                        f64::powf(self.bezier[BEZIER_HIGH_A], 3.0)
                            / self.bezier[BEZIER_HIGH_F_A]
                            / self.bezier[BEZIER_HIGH_Q_A],
                    );
                }
                if oversample {
                    self.bezier[BEZIER_HIGH_F_A] *= 0.5;
                }
                self.bezier[BEZIER_HMID_A] = f64::from(control_mid);
                self.bezier[BEZIER_MID_F_A] =
                    f64::powf(f64::from(control_mid_f) + 0.1, 3.0) * 0.07 / overallscale;
                self.bezier[BEZIER_MID_Q_A] = 0.251
                    - f64::from(control_mid_q)
                        * (self.bezier[BEZIER_HMID_A] * 0.125 + 0.875)
                        * 0.25;
                if self.bezier[BEZIER_HMID_A] > 0.0 {
                    self.bezier[BEZIER_HMID_A] = f64::sqrt(
                        f64::powf(self.bezier[BEZIER_HMID_A], 3.0)
                            / self.bezier[BEZIER_MID_F_A]
                            / self.bezier[BEZIER_MID_Q_A],
                    );
                }
                self.bezier[BEZIER_LOW_A] = f64::from(control_low);
                self.bezier[BEZIER_LOW_F_A] =
                    f64::powf(f64::from(control_low_f) + 0.25, 4.0) * 0.00015 / overallscale;
                self.bezier[BEZIER_LOW_Q_A] = 0.1251
                    - f64::from(control_low_q)
                        * (self.bezier[BEZIER_LOW_A] * 0.125 + 0.875)
                        * 0.125;
                if self.bezier[BEZIER_LOW_A] > 0.0 {
                    self.bezier[BEZIER_LOW_A] = f64::sqrt(
                        f64::powf(self.bezier[BEZIER_LOW_A], 3.0)
                            / self.bezier[BEZIER_LOW_F_A]
                            / self.bezier[BEZIER_LOW_Q_A],
                    );
                }
                self.bezier[BEZIER_MBP_PAD_A] = 1.0
                    / f64::min(
                        1.0 + self.bezier[BEZIER_HIGH_A]
                            + self.bezier[BEZIER_HMID_A]
                            + self.bezier[BEZIER_LOW_A],
                        1.0,
                    );
                self.bezier[BEZIER_THRESH_A] =
                    f64::powf(f64::from(control_comp) + 0.6180339887498949, 2.0)
                        * 1.618033988749895;
                self.bezier[BEZIER_RATIO_A] =
                    f64::powf(1.0 - f64::from(control_comp), 1.618033988749895);
                self.bezier[BEZIER_MORE_A] = f64::from(control_drive) * 10.0;
                self.bezier[BEZIER_GAIN_L_A] = f64::powf(f64::from(control_fader), 2.0);
            }
            let lerp: f64 = self.bezier[BEZIER_CYCLE];
            let la: f64 = (1.0 - lerp) * (1.0 - lerp);
            let lb: f64 = 2.0 * (1.0 - lerp) * lerp;
            let lc: f64 = lerp * lerp;
            if self.bezier[BEZIER_RETRO_B] != self.bezier[BEZIER_RETRO_B_A] {
                self.bezier[BEZIER_RETRO_B] = (self.bezier[BEZIER_RETRO_B_B]
                    + self.bezier[BEZIER_RETRO_B_C] * la
                    + self.bezier[BEZIER_RETRO_B_B] * lb
                    + self.bezier[BEZIER_RETRO_B_A] * lc)
                    * 0.5;
            }
            if self.bezier[BEZIER_HIGH] != self.bezier[BEZIER_HIGH_A] {
                self.bezier[BEZIER_HIGH] = (self.bezier[BEZIER_HIGH_B]
                    + self.bezier[BEZIER_HIGH_C] * la
                    + self.bezier[BEZIER_HIGH_B] * lb
                    + self.bezier[BEZIER_HIGH_A] * lc)
                    * 0.5;
            }
            if self.bezier[BEZIER_HMID] != self.bezier[BEZIER_HMID_A] {
                self.bezier[BEZIER_HMID] = (self.bezier[BEZIER_HMID_B]
                    + self.bezier[BEZIER_HMID_C] * la
                    + self.bezier[BEZIER_HMID_B] * lb
                    + self.bezier[BEZIER_HMID_A] * lc)
                    * 0.5;
            }
            if self.bezier[BEZIER_LOW] != self.bezier[BEZIER_LOW_A] {
                self.bezier[BEZIER_LOW] = (self.bezier[BEZIER_LOW_B]
                    + self.bezier[BEZIER_LOW_C] * la
                    + self.bezier[BEZIER_LOW_B] * lb
                    + self.bezier[BEZIER_LOW_A] * lc)
                    * 0.5;
            }
            if self.bezier[BEZIER_MBP_PAD] != self.bezier[BEZIER_MBP_PAD_A] {
                self.bezier[BEZIER_MBP_PAD] = (self.bezier[BEZIER_MBP_PAD_B]
                    + self.bezier[BEZIER_MBP_PAD_C] * la
                    + self.bezier[BEZIER_MBP_PAD_B] * lb
                    + self.bezier[BEZIER_MBP_PAD_A] * lc)
                    * 0.5;
            }
            if self.bezier[BEZIER_HIGH_F] != self.bezier[BEZIER_HIGH_F_A] {
                self.bezier[BEZIER_HIGH_F] = (self.bezier[BEZIER_HIGH_F_B]
                    + self.bezier[BEZIER_HIGH_F_C] * la
                    + self.bezier[BEZIER_HIGH_F_B] * lb
                    + self.bezier[BEZIER_HIGH_F_A] * lc)
                    * 0.5;
            }
            if self.bezier[BEZIER_MID_F] != self.bezier[BEZIER_MID_F_A] {
                self.bezier[BEZIER_MID_F] = (self.bezier[BEZIER_MID_F_B]
                    + self.bezier[BEZIER_MID_F_C] * la
                    + self.bezier[BEZIER_MID_F_B] * lb
                    + self.bezier[BEZIER_MID_F_A] * lc)
                    * 0.5;
            }
            if self.bezier[BEZIER_LOW_F] != self.bezier[BEZIER_LOW_F_A] {
                self.bezier[BEZIER_LOW_F] = (self.bezier[BEZIER_LOW_F_B]
                    + self.bezier[BEZIER_LOW_F_C] * la
                    + self.bezier[BEZIER_LOW_F_B] * lb
                    + self.bezier[BEZIER_LOW_F_A] * lc)
                    * 0.5;
            }
            if self.bezier[BEZIER_HIGH_Q] != self.bezier[BEZIER_HIGH_Q_A] {
                self.bezier[BEZIER_HIGH_Q] = (self.bezier[BEZIER_HIGH_Q_B]
                    + self.bezier[BEZIER_HIGH_Q_C] * la
                    + self.bezier[BEZIER_HIGH_Q_B] * lb
                    + self.bezier[BEZIER_HIGH_Q_A] * lc)
                    * 0.5;
            }
            if self.bezier[BEZIER_MID_Q] != self.bezier[BEZIER_MID_Q_A] {
                self.bezier[BEZIER_MID_Q] = (self.bezier[BEZIER_MID_Q_B]
                    + self.bezier[BEZIER_MID_Q_C] * la
                    + self.bezier[BEZIER_MID_Q_B] * lb
                    + self.bezier[BEZIER_MID_Q_A] * lc)
                    * 0.5;
            }
            if self.bezier[BEZIER_LOW_Q] != self.bezier[BEZIER_LOW_Q_A] {
                self.bezier[BEZIER_LOW_Q] = (self.bezier[BEZIER_LOW_Q_B]
                    + self.bezier[BEZIER_LOW_Q_C] * la
                    + self.bezier[BEZIER_LOW_Q_B] * lb
                    + self.bezier[BEZIER_LOW_Q_A] * lc)
                    * 0.5;
            }
            if self.bezier[BEZIER_THRESH] != self.bezier[BEZIER_THRESH_A] {
                self.bezier[BEZIER_THRESH] = (self.bezier[BEZIER_THRESH_B]
                    + self.bezier[BEZIER_THRESH_C] * la
                    + self.bezier[BEZIER_THRESH_B] * lb
                    + self.bezier[BEZIER_THRESH_A] * lc)
                    * 0.5;
            }
            if self.bezier[BEZIER_RATIO] != self.bezier[BEZIER_RATIO_A] {
                self.bezier[BEZIER_RATIO] = (self.bezier[BEZIER_RATIO_B]
                    + self.bezier[BEZIER_RATIO_C] * la
                    + self.bezier[BEZIER_RATIO_B] * lb
                    + self.bezier[BEZIER_RATIO_A] * lc)
                    * 0.5;
            }
            if self.bezier[BEZIER_MORE] != self.bezier[BEZIER_MORE_A] {
                self.bezier[BEZIER_MORE] = (self.bezier[BEZIER_MORE_B]
                    + self.bezier[BEZIER_MORE_C] * la
                    + self.bezier[BEZIER_MORE_B] * lb
                    + self.bezier[BEZIER_MORE_A] * lc)
                    * 0.5;
            }
            if self.bezier[BEZIER_GAIN_L] != self.bezier[BEZIER_GAIN_L_A] {
                self.bezier[BEZIER_GAIN_L] = (self.bezier[BEZIER_GAIN_L_B]
                    + self.bezier[BEZIER_GAIN_L_C] * la
                    + self.bezier[BEZIER_GAIN_L_B] * lb
                    + self.bezier[BEZIER_GAIN_L_A] * lc)
                    * 0.5;
            }
            self.rb_sample_l = self.rb_sample_l * (1.0 - self.bezier[BEZIER_RETRO_B])
                + input_sample_l * self.bezier[BEZIER_RETRO_B];
            if f64::abs(self.rb_sample_l) > 1.18e-37 {
                self.bip_delta = input_sample_l;
                input_sample_l *= self.rb_sample_l * 0.96;
                input_sample_l = input_sample_l
                    * input_sample_l
                    * -0.166666666666666
                    * (input_sample_l * input_sample_l)
                    + input_sample_l;
                input_sample_l /= self.rb_sample_l * 0.96;
                self.bip[BIP_DRB_LA] = self.bip_delta - input_sample_l;
                self.bip[BIP_DRB_LB] = self.bip[BIP_PRB_LA] - self.bip[BIP_DRB_LA];
                self.bip[BIP_PRB_LA] = self.bip[BIP_DRB_LA];
                self.bip[BIP_DRB_LC] = self.bip[BIP_PRB_LB] - self.bip[BIP_DRB_LB];
                self.bip[BIP_PRB_LB] = self.bip[BIP_DRB_LB];
                self.bip[BIP_DRB_LD] = self.bip[BIP_PRB_LC] - self.bip[BIP_DRB_LC];
                self.bip[BIP_PRB_LC] = self.bip[BIP_DRB_LC];
                let bip_drb_e: f64 = self.bip[BIP_PRB_LD] - self.bip[BIP_DRB_LD];
                self.bip[BIP_PRB_LD] = self.bip[BIP_DRB_LD];
                input_sample_l *= 1.0
                    + f64::abs(self.bip[BIP_DRB_LC]) * 0.0618
                    + f64::abs(self.bip[BIP_DRB_LD]) * -0.05982
                    + f64::abs(bip_drb_e) * 0.0206;
            }
            input_sample_l -= self.rb_sample_l * 0.92;
            if self.bezier[BEZIER_MORE] != 1.0 {
                input_sample_l *= self.bezier[BEZIER_MORE];
            }
            let dry_comp_l: f64 = input_sample_l;
            input_sample_l *= self.bez_comp_[BEZ_COMP] / self.bezier[BEZIER_THRESH];
            let ctrl: f64 = f64::min(
                highest_sample * self.bezier[BEZIER_MORE],
                f64::sqrt(self.bezier[BEZIER_THRESH])
                    * self.bez_comp_[BEZ_COMP]
                    * 0.6180339887498949,
            );
            self.bez_comp_[BEZ_MIN] = f64::max(self.bez_comp_[BEZ_MIN] - slo_rez, ctrl);
            self.bez_comp_[BEZ_CTRL] += self.bez_comp_[BEZ_MIN] * bez_rez;
            self.bez_comp_[BEZ_CYCLE] += bez_rez;
            if self.bez_comp_[BEZ_CYCLE] > bez_trim {
                self.bez_comp_[BEZ_CYCLE] = 0.0;
                self.bez_comp_[BEZ_C] = self.bez_comp_[BEZ_B];
                self.bez_comp_[BEZ_B] = self.bez_comp_[BEZ_A];
                self.bez_comp_[BEZ_A] = self.bez_comp_[BEZ_CTRL];
                self.bez_comp_[BEZ_CTRL] = 0.0;
            }
            let x_: f64 = self.bez_comp_[BEZ_CYCLE];
            self.bez_comp_[BEZ_COMP] = self.bez_comp_[BEZ_B]
                + self.bez_comp_[BEZ_C] * (1.0 - x_) * (1.0 - x_)
                + self.bez_comp_[BEZ_B] * 2.0 * (1.0 - x_) * x_
                + self.bez_comp_[BEZ_A] * x_ * x_;
            self.bez_comp_[BEZ_COMP] = 1.0 - f64::min(self.bez_comp_[BEZ_COMP], 0.9999);
            input_sample_l = input_sample_l
                * (1.0 - self.bezier[BEZIER_RATIO])
                * self.bez_comp_[BEZ_COMP]
                * self.bezier[BEZIER_THRESH];
            input_sample_l += dry_comp_l
                * self.bezier[BEZIER_RATIO]
                * (1.0 - self.bez_comp_[BEZ_COMP] * (1.0 - self.bezier[BEZIER_RATIO]));
            input_sample_l *= self.bezier[BEZIER_MORE];
            self.bip_delta = input_sample_l;
            input_sample_l = input_sample_l.clamp(-2.305929007734908, 2.305929007734908);
            let addtwo: f64 = input_sample_l * input_sample_l;
            let mut empower: f64 = input_sample_l * addtwo;
            input_sample_l -= empower / 6.0;
            empower *= addtwo;
            input_sample_l += empower / 69.0;
            empower *= addtwo;
            input_sample_l -= empower / 2530.08;
            empower *= addtwo;
            input_sample_l += empower / 224985.6;
            empower *= addtwo;
            input_sample_l -= empower / f64::from(9979200.0f32);
            self.bip[BIP_DV_AA] = self.bip_delta - input_sample_l;
            self.bip[BIP_DV_AB] = self.bip[BIP_PV_AA] - self.bip[BIP_DV_AA];
            self.bip[BIP_PV_AA] = self.bip[BIP_DV_AA];
            self.bip[BIP_DV_AC] = self.bip[BIP_PV_AB] - self.bip[BIP_DV_AB];
            self.bip[BIP_PV_AB] = self.bip[BIP_DV_AB];
            self.bip[BIP_DV_AD] = self.bip[BIP_PV_AC] - self.bip[BIP_DV_AC];
            self.bip[BIP_PV_AC] = self.bip[BIP_DV_AC];
            let bip_dv_e: f64 = self.bip[BIP_PV_AD] - self.bip[BIP_DV_AD];
            self.bip[BIP_PV_AD] = self.bip[BIP_DV_AD];
            input_sample_l *= 1.0
                + f64::abs(self.bip[BIP_DV_AC]) * 0.0618
                + f64::abs(self.bip[BIP_DV_AD]) * -0.05982
                + f64::abs(bip_dv_e) * 0.0206;
            let mbp_sample: f64 = input_sample_l;
            input_sample_l *= self.bezier[BEZIER_MBP_PAD];
            if oversample {
                self.mbp[MBP_HIGH_NL] += self.bezier[BEZIER_HIGH_F] * self.mbp[MBP_HIGH_OL];
                self.mbp[MBP_HIGH_OL] = self.bezier[BEZIER_HIGH_F]
                    * (self.bezier[BEZIER_HIGH_Q] * (self.mbp[MBP_HIGH_LAST_L] + mbp_sample) * 0.5)
                    - self.mbp[MBP_HIGH_NL]
                    - self.bezier[BEZIER_HIGH_Q] * self.mbp[MBP_HIGH_OL]
                    + self.mbp[MBP_HIGH_OL];
                self.mbp[MBP_HIGH_AL] = 0.5 * self.mbp[MBP_HIGH_AL] + self.mbp[MBP_HIGH_OL];
                self.mbp[MBP_HIGH_BL] = 0.5 * self.mbp[MBP_HIGH_BL] + self.mbp[MBP_HIGH_AL];
                self.mbp[MBP_HIGH_CL] = 0.5 * self.mbp[MBP_HIGH_CL] + self.mbp[MBP_HIGH_BL];
                self.mbp[MBP_HIGH_LAST_L] = mbp_sample;
            }
            self.mbp[MBP_HIGH_NL] += self.bezier[BEZIER_HIGH_F] * self.mbp[MBP_HIGH_OL];
            self.mbp[MBP_HIGH_OL] = self.bezier[BEZIER_HIGH_F]
                * (self.bezier[BEZIER_HIGH_Q] * mbp_sample)
                - self.mbp[MBP_HIGH_NL]
                - self.bezier[BEZIER_HIGH_Q] * self.mbp[MBP_HIGH_OL]
                + self.mbp[MBP_HIGH_OL];
            self.mbp[MBP_HIGH_AL] = 0.5 * self.mbp[MBP_HIGH_AL] + self.mbp[MBP_HIGH_OL];
            self.mbp[MBP_HIGH_BL] = 0.5 * self.mbp[MBP_HIGH_BL] + self.mbp[MBP_HIGH_AL];
            self.mbp[MBP_HIGH_CL] = 0.5 * self.mbp[MBP_HIGH_CL] + self.mbp[MBP_HIGH_BL];
            input_sample_l += crate::mid_bump::band(
                &mut self.mbp[MBP_HIGH_NL..=MBP_HIGH_CL],
                self.bezier[BEZIER_HIGH],
            );
            self.mbp[MBP_MID_NL] += self.bezier[BEZIER_MID_F] * self.mbp[MBP_MID_OL];
            self.mbp[MBP_MID_OL] = self.bezier[BEZIER_MID_F]
                * (self.bezier[BEZIER_MID_Q] * mbp_sample)
                - self.mbp[MBP_MID_NL]
                - self.bezier[BEZIER_MID_Q] * self.mbp[MBP_MID_OL]
                + self.mbp[MBP_MID_OL];
            self.mbp[MBP_MID_AL] = 0.5 * self.mbp[MBP_MID_AL] + self.mbp[MBP_MID_OL];
            self.mbp[MBP_MID_BL] = 0.5 * self.mbp[MBP_MID_BL] + self.mbp[MBP_MID_AL];
            self.mbp[MBP_MID_CL] = 0.5 * self.mbp[MBP_MID_CL] + self.mbp[MBP_MID_BL];
            self.mbp[MBP_MID_DL] = 0.5 * self.mbp[MBP_MID_DL] + self.mbp[MBP_MID_CL];
            input_sample_l += crate::mid_bump::band(
                &mut self.mbp[MBP_MID_NL..=MBP_MID_DL],
                self.bezier[BEZIER_HMID],
            );
            self.mbp[MBP_LOW_NL] += self.bezier[BEZIER_LOW_F] * self.mbp[MBP_LOW_OL];
            self.mbp[MBP_LOW_OL] = self.bezier[BEZIER_LOW_F]
                * (self.bezier[BEZIER_LOW_Q] * mbp_sample)
                - self.mbp[MBP_LOW_NL]
                - self.bezier[BEZIER_LOW_Q] * self.mbp[MBP_LOW_OL]
                + self.mbp[MBP_LOW_OL];
            self.mbp[MBP_LOW_AL] = 0.5 * self.mbp[MBP_LOW_AL] + self.mbp[MBP_LOW_OL];
            self.mbp[MBP_LOW_BL] = 0.5 * self.mbp[MBP_LOW_BL] + self.mbp[MBP_LOW_AL];
            self.mbp[MBP_LOW_CL] = 0.5 * self.mbp[MBP_LOW_CL] + self.mbp[MBP_LOW_BL];
            self.mbp[MBP_LOW_DL] = 0.5 * self.mbp[MBP_LOW_DL] + self.mbp[MBP_LOW_CL];
            self.mbp[MBP_LOW_EL] = 0.5 * self.mbp[MBP_LOW_EL] + self.mbp[MBP_LOW_DL];
            input_sample_l += crate::mid_bump::band(
                &mut self.mbp[MBP_LOW_NL..=MBP_LOW_EL],
                self.bezier[BEZIER_LOW],
            );
            input_sample_l *= self.bezier[BEZIER_GAIN_L];
            if plugin_mode <= 0.5 {
                let dry_l: f64 = input_sample_l;
                if input_sample_l > 1.0 {
                    input_sample_l = 1.0;
                } else if input_sample_l > 0.0 {
                    input_sample_l = -f64::exp_m1(f64::ln_1p(-input_sample_l) * 1.618033988749895);
                }
                if input_sample_l < -1.0 {
                    input_sample_l = -1.0;
                } else if input_sample_l < 0.0 {
                    input_sample_l = f64::exp_m1(f64::ln_1p(input_sample_l) * 1.618033988749895);
                }
                self.bip[BIP_DV_LA] = (dry_l - input_sample_l).clamp(-1.0, 1.0);
                self.bip[BIP_DV_LB] = self.bip[BIP_PV_LA] - self.bip[BIP_DV_LA];
                self.bip[BIP_PV_LA] = self.bip[BIP_DV_LA];
                self.bip[BIP_DV_LC] = self.bip[BIP_PV_LB] - self.bip[BIP_DV_LB];
                self.bip[BIP_PV_LB] = self.bip[BIP_DV_LB];
                self.bip[BIP_DV_LD] = self.bip[BIP_PV_LC] - self.bip[BIP_DV_LC];
                self.bip[BIP_PV_LC] = self.bip[BIP_DV_LC];
                let bip_dv_e: f64 = self.bip[BIP_PV_LD] - self.bip[BIP_DV_LD];
                self.bip[BIP_PV_LD] = self.bip[BIP_DV_LD];
                input_sample_l *= 1.0
                    + f64::abs(self.bip[BIP_DV_LC]) * 0.0618
                    + f64::abs(self.bip[BIP_DV_LD]) * -0.05982
                    + f64::abs(bip_dv_e) * 0.0206;
                if plugin_mode > f64::from(0.0f32) {
                    input_sample_l =
                        input_sample_l * (1.0 - plugin_mode * 2.0) + dry_l * (plugin_mode * 2.0);
                }
            }

            let expon: i32 = crate::noise::exponent(f64::from(input_sample_l as f32));
            crate::noise::xorshift(&mut self.fpd_l);
            input_sample_l += (f64::from(self.fpd_l) - 2147483647.0)
                * 3.553e-44
                * f64::powf(2.0, f64::from(expon + 62));
            *left_sample = input_sample_l;
        }
    }
}
