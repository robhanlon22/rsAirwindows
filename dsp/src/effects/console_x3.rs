//! ConsoleX3 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ConsoleX3",
    "rscx3a",
    &[
        Parameter::new("High", 0.5).unit("eq"),
        Parameter::new("HMid", 0.5),
        Parameter::new("LMid", 0.5),
        Parameter::new("Bass", 0.5),
        Parameter::new("HighF", 0.5).unit("freq"),
        Parameter::new("HMidF", 0.5),
        Parameter::new("LMidF", 0.5),
        Parameter::new("BassF", 0.5),
        Parameter::new("Thresh", 1.0).unit("comp"),
        Parameter::new("Attack", 0.382),
        Parameter::new("Release", 0.618),
        Parameter::new("Inv/Wet", 1.0),
        Parameter::new("Input", 0.5).unit("trim"),
        Parameter::new("Cha/Bus", 0.0).unit("mode"),
        Parameter::new("Smooth", 0.5),
        Parameter::new("More", 0.0).unit("tape"),
        Parameter::new("Lowpass", 1.0),
        Parameter::new("LowpasQ", 0.0),
        Parameter::new("Hipass", 0.0),
        Parameter::new("HipassQ", 0.0),
        Parameter::new("Pan", 0.5).unit("pan"),
        Parameter::new("Fader", 1.0).unit("fader"),
    ],
);

const BEZIER_HIGH_A: usize = 0;
const BEZIER_HIGH_B: usize = 1;
const BEZIER_HIGH_C: usize = 2;
const BEZIER_HIGH: usize = 3;
const BEZIER_HMID_A: usize = 4;
const BEZIER_HMID_B: usize = 5;
const BEZIER_HMID_C: usize = 6;
const BEZIER_HMID: usize = 7;
const BEZIER_LMID_A: usize = 8;
const BEZIER_LMID_B: usize = 9;
const BEZIER_LMID_C: usize = 10;
const BEZIER_LMID: usize = 11;
const BEZIER_BASS_A: usize = 12;
const BEZIER_BASS_B: usize = 13;
const BEZIER_BASS_C: usize = 14;
const BEZIER_BASS: usize = 15;
const BEZIER_HIGH_Q_A: usize = 16;
const BEZIER_HIGH_Q_B: usize = 17;
const BEZIER_HIGH_Q_C: usize = 18;
const BEZIER_HIGH_Q: usize = 19;
const BEZIER_MID_Q_A: usize = 20;
const BEZIER_MID_Q_B: usize = 21;
const BEZIER_MID_Q_C: usize = 22;
const BEZIER_MID_Q: usize = 23;
const BEZIER_LOW_Q_A: usize = 24;
const BEZIER_LOW_Q_B: usize = 25;
const BEZIER_LOW_Q_C: usize = 26;
const BEZIER_LOW_Q: usize = 27;
const BEZIER_THRESH_A: usize = 28;
const BEZIER_THRESH_B: usize = 29;
const BEZIER_THRESH_C: usize = 30;
const BEZIER_THRESH: usize = 31;
const BEZIER_RATIO_A: usize = 32;
const BEZIER_RATIO_B: usize = 33;
const BEZIER_RATIO_C: usize = 34;
const BEZIER_RATIO: usize = 35;
const BEZIER_MORE_A: usize = 36;
const BEZIER_MORE_B: usize = 37;
const BEZIER_MORE_C: usize = 38;
const BEZIER_MORE: usize = 39;
const BEZIER_L_FREQ_A: usize = 40;
const BEZIER_L_FREQ_B: usize = 41;
const BEZIER_L_FREQ_C: usize = 42;
const BEZIER_L_FREQ: usize = 43;
const BEZIER_H_FREQ_A: usize = 44;
const BEZIER_H_FREQ_B: usize = 45;
const BEZIER_H_FREQ_C: usize = 46;
const BEZIER_H_FREQ: usize = 47;
const BEZIER_GAIN_L_A: usize = 48;
const BEZIER_GAIN_L_B: usize = 49;
const BEZIER_GAIN_L_C: usize = 50;
const BEZIER_GAIN_L: usize = 51;
const BEZIER_GAIN_R_A: usize = 52;
const BEZIER_GAIN_R_B: usize = 53;
const BEZIER_GAIN_R_C: usize = 54;
const BEZIER_GAIN_R: usize = 55;
const BEZIER_CYCLE: usize = 56;
const BEZ_HMAL: usize = 0;
const BEZ_HMBL: usize = 1;
const BEZ_HMCL: usize = 2;
const BEZ_HMDL: usize = 3;
const BEZ_MAL: usize = 4;
const BEZ_MBL: usize = 5;
const BEZ_MCL: usize = 6;
const BEZ_MDL: usize = 7;
const BEZ_LMAL: usize = 8;
const BEZ_LMBL: usize = 9;
const BEZ_LMCL: usize = 10;
const BEZ_LMDL: usize = 11;
const BEZ_HMAR: usize = 12;
const BEZ_HMBR: usize = 13;
const BEZ_HMCR: usize = 14;
const BEZ_HMDR: usize = 15;
const BEZ_H_MCYCLE: usize = 16;
const BEZ_MAR: usize = 17;
const BEZ_MBR: usize = 18;
const BEZ_MCR: usize = 19;
const BEZ_MDR: usize = 20;
const BEZ_MCYCLE: usize = 21;
const BEZ_LMAR: usize = 22;
const BEZ_LMBR: usize = 23;
const BEZ_LMCR: usize = 24;
const BEZ_LMDR: usize = 25;
const BEZ_L_MCYCLE: usize = 26;
const BEZ_A: usize = 0;
const BEZ_B: usize = 1;
const BEZ_C: usize = 2;
const BEZ_CTRL: usize = 3;
const BEZ_CYCLE: usize = 4;
const BEZ_MIN: usize = 5;
const BEZ_COMP: usize = 6;
const BIP_DV_AA: usize = 0;
const BIP_DV_AB: usize = 1;
const BIP_DV_AC: usize = 2;
const BIP_DV_AD: usize = 3;
const BIP_PV_AA: usize = 4;
const BIP_PV_AB: usize = 5;
const BIP_PV_AC: usize = 6;
const BIP_PV_AD: usize = 7;
const BIP_DV_BA: usize = 8;
const BIP_DV_BB: usize = 9;
const BIP_DV_BC: usize = 10;
const BIP_DV_BD: usize = 11;
const BIP_PV_BA: usize = 12;
const BIP_PV_BB: usize = 13;
const BIP_PV_BC: usize = 14;
const BIP_PV_BD: usize = 15;
const BIP_DV_LA: usize = 16;
const BIP_DV_LB: usize = 17;
const BIP_DV_LC: usize = 18;
const BIP_DV_LD: usize = 19;
const BIP_PV_LA: usize = 20;
const BIP_PV_LB: usize = 21;
const BIP_PV_LC: usize = 22;
const BIP_PV_LD: usize = 23;
const BIP_DV_RA: usize = 24;
const BIP_DV_RB: usize = 25;
const BIP_DV_RC: usize = 26;
const BIP_DV_RD: usize = 27;
const BIP_PV_RA: usize = 28;
const BIP_PV_RB: usize = 29;
const BIP_PV_RC: usize = 30;
const BIP_PV_RD: usize = 31;
#[derive(Debug)]
struct State {
    bezier: [f64; 57],
    bez_eq: [[f64; 3]; 27],
    bez_comp_: [f64; 7],
    iir_h_position_l: [f64; 29],
    iir_h_angle_l: [f64; 29],
    iir_h_position_r: [f64; 29],
    iir_h_angle_r: [f64; 29],
    h_bypass: bool,
    iir_l_position_l: [f64; 29],
    iir_l_angle_l: [f64; 29],
    iir_l_position_r: [f64; 29],
    iir_l_angle_r: [f64; 29],
    l_bypass: bool,
    bip: [f64; 32],
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            bezier: [0.0; 57],
            bez_eq: [[0.0; 3]; 27],
            bez_comp_: [0.0; 7],
            iir_h_position_l: [0.0; 29],
            iir_h_angle_l: [0.0; 29],
            iir_h_position_r: [0.0; 29],
            iir_h_angle_r: [0.0; 29],
            h_bypass: false,
            iir_l_position_l: [0.0; 29],
            iir_l_angle_l: [0.0; 29],
            iir_l_position_r: [0.0; 29],
            iir_l_angle_r: [0.0; 29],
            l_bypass: false,
            bip: [0.0; 32],
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<22> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 22],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_high, control_h_mid, control_l_mid, control_bass, control_high_f, control_h_mid_f, control_l_mid_f, control_bass_f, control_thresh, control_attack, control_release, control_inv_wet, control_input, control_cha_bus, control_smooth, control_more, control_lowpass, control_lowpas_q, control_hipass, control_hipass_q, control_pan, control_fader] =
            params;
        let overallscale = crate::math::scale(sample_rate);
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

        let gain_trim = f64::from(control_input) * 2.0;
        let treble_ref = f64::from(control_high_f) - 0.3;
        let highmid_ref = f64::from(control_h_mid_f) - 0.5;
        let lowmid_ref = f64::from(control_l_mid_f) - 0.7;
        let bass_ref = f64::from(control_bass_f) - 0.9;
        let mut h_mderez: f64 = 0.75 + treble_ref * 0.25;
        let mut l_mderez: f64 = 0.25 + bass_ref * 0.25;
        let mut mderez: f64 = (h_mderez + l_mderez + highmid_ref + lowmid_ref) * 0.25;
        h_mderez /= overallscale;
        mderez /= overallscale;
        l_mderez /= overallscale;
        if h_mderez > 1.0 {
            h_mderez = 1.0;
        }
        stepped = 999999;
        if h_mderez > 1e-06 {
            stepped = (1.0 / h_mderez) as i32;
        }
        h_mderez = 0.99999999 / f64::from(stepped);
        let h_mtrim: f64 = 1.0 - h_mderez * (f64::from(stepped) / (f64::from(stepped) + 1.0));
        stepped = 999999;
        if mderez > 1e-06 {
            stepped = (1.0 / mderez) as i32;
        }
        mderez = 0.99999999 / f64::from(stepped);
        let mtrim: f64 = 1.0 - mderez * (f64::from(stepped) / (f64::from(stepped) + 1.0));
        stepped = 999999;
        if l_mderez > 1e-06 {
            stepped = (1.0 / l_mderez) as i32;
        }
        l_mderez = 0.99999999 / f64::from(stepped);
        let l_mtrim: f64 = 1.0 - l_mderez * (f64::from(stepped) / (f64::from(stepped) + 1.0));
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
        let mut sqr_thresh: f64 = 1.0;
        let bez_thresh: f64 = self.bezier[BEZIER_THRESH];
        let inv_dry: f64 = self.bezier[BEZIER_RATIO];
        let compress: bool = f64::from(control_inv_wet) > 0.499999;
        // The smoother starts at zero. Do not divide by the previous block's
        // threshold until the first positive value has reached the detector.
        let comp_bypass = f64::from(control_thresh) > 0.9999 || bez_thresh <= 0.0;
        let tape_bypass: bool = f64::from(control_more) < 0.0001;
        let plugin_mode = f64::from(control_cha_bus);
        let lpoles: i32 = (f64::powf(f64::from(control_lowpas_q) * 3.0, 3.0) + 1.0) as i32;
        let hpoles: i32 = (f64::powf(f64::from(control_hipass_q) * 3.0, 3.0) + 1.0) as i32;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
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
                self.bip[BIP_DV_LA] = dry_l - input_sample_l;
                self.bip[BIP_DV_LB] = self.bip[BIP_PV_LA] - self.bip[BIP_DV_LA];
                self.bip[BIP_PV_LA] = self.bip[BIP_DV_LA];
                self.bip[BIP_DV_LC] = self.bip[BIP_PV_LB] - self.bip[BIP_DV_LB];
                self.bip[BIP_PV_LB] = self.bip[BIP_DV_LB];
                self.bip[BIP_DV_LD] = self.bip[BIP_PV_LC] - self.bip[BIP_DV_LC];
                self.bip[BIP_PV_LC] = self.bip[BIP_DV_LC];
                let mut bip_dv_e: f64 = self.bip[BIP_PV_LD] - self.bip[BIP_DV_LD];
                self.bip[BIP_PV_LD] = self.bip[BIP_DV_LD];
                input_sample_l *= 1.0
                    + f64::abs(self.bip[BIP_DV_LC]) * 0.0618
                    + f64::abs(self.bip[BIP_DV_LD]) * -0.05982
                    + f64::abs(bip_dv_e) * 0.0206;
                let dry_r: f64 = input_sample_r;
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
                self.bip[BIP_DV_RA] = dry_r - input_sample_r;
                self.bip[BIP_DV_RB] = self.bip[BIP_PV_RA] - self.bip[BIP_DV_RA];
                self.bip[BIP_PV_RA] = self.bip[BIP_DV_RA];
                self.bip[BIP_DV_RC] = self.bip[BIP_PV_RB] - self.bip[BIP_DV_RB];
                self.bip[BIP_PV_RB] = self.bip[BIP_DV_RB];
                self.bip[BIP_DV_RD] = self.bip[BIP_PV_RC] - self.bip[BIP_DV_RC];
                self.bip[BIP_PV_RC] = self.bip[BIP_DV_RC];
                bip_dv_e = self.bip[BIP_PV_RD] - self.bip[BIP_DV_RD];
                self.bip[BIP_PV_RD] = self.bip[BIP_DV_RD];
                input_sample_r *= 1.0
                    + f64::abs(self.bip[BIP_DV_RC]) * 0.0618
                    + f64::abs(self.bip[BIP_DV_RD]) * -0.05982
                    + f64::abs(bip_dv_e) * 0.0206;
                if plugin_mode < f64::from(1.0f32) {
                    input_sample_l = dry_l * (1.0 - (plugin_mode - 0.5) * 2.0)
                        + input_sample_l * ((plugin_mode - 0.5) * 2.0);
                    input_sample_r = dry_r * (1.0 - (plugin_mode - 0.5) * 2.0)
                        + input_sample_r * ((plugin_mode - 0.5) * 2.0);
                }
            }
            self.bezier[BEZIER_CYCLE] += bezier_rez;
            if self.bezier[BEZIER_CYCLE] > bezier_trim {
                self.bezier[BEZIER_CYCLE] = 0.0;
                self.bezier[BEZIER_HIGH_C] = self.bezier[BEZIER_HIGH_B];
                self.bezier[BEZIER_HIGH_B] = self.bezier[BEZIER_HIGH_A];
                self.bezier[BEZIER_HMID_C] = self.bezier[BEZIER_HMID_B];
                self.bezier[BEZIER_HMID_B] = self.bezier[BEZIER_HMID_A];
                self.bezier[BEZIER_LMID_C] = self.bezier[BEZIER_LMID_B];
                self.bezier[BEZIER_LMID_B] = self.bezier[BEZIER_LMID_A];
                self.bezier[BEZIER_BASS_C] = self.bezier[BEZIER_BASS_B];
                self.bezier[BEZIER_BASS_B] = self.bezier[BEZIER_BASS_A];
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
                self.bezier[BEZIER_L_FREQ_C] = self.bezier[BEZIER_L_FREQ_B];
                self.bezier[BEZIER_L_FREQ_B] = self.bezier[BEZIER_L_FREQ_A];
                self.bezier[BEZIER_H_FREQ_C] = self.bezier[BEZIER_H_FREQ_B];
                self.bezier[BEZIER_H_FREQ_B] = self.bezier[BEZIER_H_FREQ_A];
                self.bezier[BEZIER_GAIN_L_C] = self.bezier[BEZIER_GAIN_L_B];
                self.bezier[BEZIER_GAIN_L_B] = self.bezier[BEZIER_GAIN_L_A];
                self.bezier[BEZIER_GAIN_R_C] = self.bezier[BEZIER_GAIN_R_B];
                self.bezier[BEZIER_GAIN_R_B] = self.bezier[BEZIER_GAIN_R_A];
                self.bezier[BEZIER_HIGH_A] =
                    (f64::powf(f64::from(control_high) + 0.5, 3.0) + 3.0) * 0.25;
                self.bezier[BEZIER_HMID_A] =
                    (f64::powf(f64::from(control_h_mid) + 0.5, 3.0) + 3.0) * 0.25;
                self.bezier[BEZIER_LMID_A] =
                    (f64::powf(f64::from(control_l_mid) + 0.5, 3.0) + 3.0) * 0.25;
                self.bezier[BEZIER_BASS_A] =
                    (f64::powf(f64::from(control_bass) + 0.5, 3.0) + 3.0) * 0.25;
                self.bezier[BEZIER_HIGH_Q_A] = 0.84 + (highmid_ref - treble_ref) * 0.1666666;
                self.bezier[BEZIER_MID_Q_A] = 0.84 + (lowmid_ref - highmid_ref) * 0.1666666;
                self.bezier[BEZIER_LOW_Q_A] = 0.84 + (bass_ref - lowmid_ref) * 0.1666666;
                self.bezier[BEZIER_THRESH_A] =
                    f64::powf(f64::from(control_thresh) + 0.6180339887498949, 2.0)
                        * 1.618033988749895;
                sqr_thresh = f64::sqrt(self.bezier[BEZIER_THRESH_A]);
                self.bezier[BEZIER_RATIO_A] = f64::powf(
                    1.0 - f64::abs(f64::from(control_inv_wet) - 0.5) * 2.0,
                    1.618033988749895,
                );
                self.bezier[BEZIER_MORE_A] = f64::from(control_more) * 3.0 + 1.0;
                self.bezier[BEZIER_L_FREQ_A] =
                    f64::powf(f64::max(f64::from(control_lowpass), 0.002), overallscale);
                self.bezier[BEZIER_H_FREQ_A] =
                    f64::powf(f64::from(control_hipass), overallscale + 2.0);
                let gain = f64::powf(f64::from(control_fader), 2.0) * 1.414213562373094;
                self.bezier[BEZIER_GAIN_L_A] = gain
                    * f64::sin(
                        std::f64::consts::FRAC_PI_2
                            - f64::from(control_pan) * std::f64::consts::FRAC_PI_2,
                    );
                self.bezier[BEZIER_GAIN_R_A] =
                    gain * f64::sin(f64::from(control_pan) * std::f64::consts::FRAC_PI_2);
            }
            let lerp: f64 = self.bezier[BEZIER_CYCLE];
            let la: f64 = (1.0 - lerp) * (1.0 - lerp);
            let lb: f64 = 2.0 * (1.0 - lerp) * lerp;
            let lc: f64 = lerp * lerp;
            self.bezier[BEZIER_HIGH] = (self.bezier[BEZIER_HIGH_B]
                + self.bezier[BEZIER_HIGH_C] * la
                + self.bezier[BEZIER_HIGH_B] * lb
                + self.bezier[BEZIER_HIGH_A] * lc)
                * 0.5;
            self.bezier[BEZIER_HMID] = (self.bezier[BEZIER_HMID_B]
                + self.bezier[BEZIER_HMID_C] * la
                + self.bezier[BEZIER_HMID_B] * lb
                + self.bezier[BEZIER_HMID_A] * lc)
                * 0.5;
            self.bezier[BEZIER_LMID] = (self.bezier[BEZIER_LMID_B]
                + self.bezier[BEZIER_LMID_C] * la
                + self.bezier[BEZIER_LMID_B] * lb
                + self.bezier[BEZIER_LMID_A] * lc)
                * 0.5;
            self.bezier[BEZIER_BASS] = (self.bezier[BEZIER_BASS_B]
                + self.bezier[BEZIER_BASS_C] * la
                + self.bezier[BEZIER_BASS_B] * lb
                + self.bezier[BEZIER_BASS_A] * lc)
                * 0.5;
            self.bezier[BEZIER_HIGH_Q] = (self.bezier[BEZIER_HIGH_Q_B]
                + self.bezier[BEZIER_HIGH_Q_C] * la
                + self.bezier[BEZIER_HIGH_Q_B] * lb
                + self.bezier[BEZIER_HIGH_Q_A] * lc)
                * 0.5;
            self.bezier[BEZIER_MID_Q] = (self.bezier[BEZIER_MID_Q_B]
                + self.bezier[BEZIER_MID_Q_C] * la
                + self.bezier[BEZIER_MID_Q_B] * lb
                + self.bezier[BEZIER_MID_Q_A] * lc)
                * 0.5;
            self.bezier[BEZIER_LOW_Q] = (self.bezier[BEZIER_LOW_Q_B]
                + self.bezier[BEZIER_LOW_Q_C] * la
                + self.bezier[BEZIER_LOW_Q_B] * lb
                + self.bezier[BEZIER_LOW_Q_A] * lc)
                * 0.5;
            self.bezier[BEZIER_THRESH] = (self.bezier[BEZIER_THRESH_B]
                + self.bezier[BEZIER_THRESH_C] * la
                + self.bezier[BEZIER_THRESH_B] * lb
                + self.bezier[BEZIER_THRESH_A] * lc)
                * 0.5;
            self.bezier[BEZIER_RATIO] = (self.bezier[BEZIER_RATIO_B]
                + self.bezier[BEZIER_RATIO_C] * la
                + self.bezier[BEZIER_RATIO_B] * lb
                + self.bezier[BEZIER_RATIO_A] * lc)
                * 0.5;
            self.bezier[BEZIER_MORE] = (self.bezier[BEZIER_MORE_B]
                + self.bezier[BEZIER_MORE_C] * la
                + self.bezier[BEZIER_MORE_B] * lb
                + self.bezier[BEZIER_MORE_A] * lc)
                * 0.5;
            self.bezier[BEZIER_L_FREQ] = (self.bezier[BEZIER_L_FREQ_B]
                + self.bezier[BEZIER_L_FREQ_C] * la
                + self.bezier[BEZIER_L_FREQ_B] * lb
                + self.bezier[BEZIER_L_FREQ_A] * lc)
                * 0.5;
            self.bezier[BEZIER_H_FREQ] = (self.bezier[BEZIER_H_FREQ_B]
                + self.bezier[BEZIER_H_FREQ_C] * la
                + self.bezier[BEZIER_H_FREQ_B] * lb
                + self.bezier[BEZIER_H_FREQ_A] * lc)
                * 0.5;
            self.bezier[BEZIER_GAIN_L] = (self.bezier[BEZIER_GAIN_L_B]
                + self.bezier[BEZIER_GAIN_L_C] * la
                + self.bezier[BEZIER_GAIN_L_B] * lb
                + self.bezier[BEZIER_GAIN_L_A] * lc)
                * 0.5;
            self.bezier[BEZIER_GAIN_R] = (self.bezier[BEZIER_GAIN_R_B]
                + self.bezier[BEZIER_GAIN_R_C] * la
                + self.bezier[BEZIER_GAIN_R_B] * lb
                + self.bezier[BEZIER_GAIN_R_A] * lc)
                * 0.5;
            if gain_trim != 1.0 {
                input_sample_l *= gain_trim;
                input_sample_r *= gain_trim;
            }
            let mut high_l: f64 = input_sample_l;
            let mut high_r: f64 = input_sample_r;
            self.bez_eq[BEZ_H_MCYCLE][0] += h_mderez;
            self.bez_eq[BEZ_HMAL][0] += high_l * h_mderez;
            self.bez_eq[BEZ_HMAR][0] += high_r * h_mderez;
            if self.bez_eq[BEZ_H_MCYCLE][0] > h_mtrim {
                self.bez_eq[BEZ_HMDL][0] = self.bez_eq[BEZ_HMCL][0];
                self.bez_eq[BEZ_HMCL][0] = self.bez_eq[BEZ_HMBL][0];
                self.bez_eq[BEZ_HMBL][0] = self.bez_eq[BEZ_HMAL][0] * (0.5 - h_mderez * 0.082);
                self.bez_eq[BEZ_HMAL][0] = 0.0;
                self.bez_eq[BEZ_HMDR][0] = self.bez_eq[BEZ_HMCR][0];
                self.bez_eq[BEZ_HMCR][0] = self.bez_eq[BEZ_HMBR][0];
                self.bez_eq[BEZ_HMBR][0] = self.bez_eq[BEZ_HMAR][0] * (0.5 - h_mderez * 0.082);
                self.bez_eq[BEZ_HMAR][0] = 0.0;
                self.bez_eq[BEZ_H_MCYCLE][0] = 0.0;
            }
            let mut x_: f64 = self.bez_eq[BEZ_H_MCYCLE][0];
            let mut hmid_l: f64 =
                self.bez_eq[BEZ_HMCL][0] + self.bez_eq[BEZ_HMDL][0] * (1.0 - x_) * (1.0 - x_);
            hmid_l += self.bez_eq[BEZ_HMCL][0] * 2.0 * (1.0 - x_) * x_
                + self.bez_eq[BEZ_HMBL][0] * x_ * x_;
            hmid_l *= self.bezier[BEZIER_HIGH_Q];
            high_l -= hmid_l;
            let mut hmid_r: f64 =
                self.bez_eq[BEZ_HMCR][0] + self.bez_eq[BEZ_HMDR][0] * (1.0 - x_) * (1.0 - x_);
            hmid_r += self.bez_eq[BEZ_HMCR][0] * 2.0 * (1.0 - x_) * x_
                + self.bez_eq[BEZ_HMBR][0] * x_ * x_;
            hmid_r *= self.bezier[BEZIER_HIGH_Q];
            high_r -= hmid_r;
            self.bez_eq[BEZ_MCYCLE][0] += mderez;
            self.bez_eq[BEZ_MAL][0] += hmid_l * mderez;
            self.bez_eq[BEZ_MAR][0] += hmid_r * mderez;
            if self.bez_eq[BEZ_MCYCLE][0] > mtrim {
                self.bez_eq[BEZ_MDL][0] = self.bez_eq[BEZ_MCL][0];
                self.bez_eq[BEZ_MCL][0] = self.bez_eq[BEZ_MBL][0];
                self.bez_eq[BEZ_MBL][0] = self.bez_eq[BEZ_MAL][0] * (0.5 - mderez * 0.082);
                self.bez_eq[BEZ_MAL][0] = 0.0;
                self.bez_eq[BEZ_MDR][0] = self.bez_eq[BEZ_MCR][0];
                self.bez_eq[BEZ_MCR][0] = self.bez_eq[BEZ_MBR][0];
                self.bez_eq[BEZ_MBR][0] = self.bez_eq[BEZ_MAR][0] * (0.5 - mderez * 0.082);
                self.bez_eq[BEZ_MAR][0] = 0.0;
                self.bez_eq[BEZ_MCYCLE][0] = 0.0;
            }
            x_ = self.bez_eq[BEZ_MCYCLE][0];
            let mut lmid_l: f64 =
                self.bez_eq[BEZ_MCL][0] + self.bez_eq[BEZ_MDL][0] * (1.0 - x_) * (1.0 - x_);
            lmid_l +=
                self.bez_eq[BEZ_MCL][0] * 2.0 * (1.0 - x_) * x_ + self.bez_eq[BEZ_MBL][0] * x_ * x_;
            lmid_l *= self.bezier[BEZIER_MID_Q];
            hmid_l -= lmid_l;
            let mut lmid_r: f64 =
                self.bez_eq[BEZ_MCR][0] + self.bez_eq[BEZ_MDR][0] * (1.0 - x_) * (1.0 - x_);
            lmid_r +=
                self.bez_eq[BEZ_MCR][0] * 2.0 * (1.0 - x_) * x_ + self.bez_eq[BEZ_MBR][0] * x_ * x_;
            lmid_r *= self.bezier[BEZIER_MID_Q];
            hmid_r -= lmid_r;
            self.bez_eq[BEZ_L_MCYCLE][0] += l_mderez;
            self.bez_eq[BEZ_LMAL][0] += lmid_l * l_mderez;
            self.bez_eq[BEZ_LMAR][0] += lmid_r * l_mderez;
            if self.bez_eq[BEZ_L_MCYCLE][0] > l_mtrim {
                self.bez_eq[BEZ_LMDL][0] = self.bez_eq[BEZ_LMCL][0];
                self.bez_eq[BEZ_LMCL][0] = self.bez_eq[BEZ_LMBL][0];
                self.bez_eq[BEZ_LMBL][0] = self.bez_eq[BEZ_LMAL][0] * (0.5 - l_mderez * 0.082);
                self.bez_eq[BEZ_LMAL][0] = 0.0;
                self.bez_eq[BEZ_LMDR][0] = self.bez_eq[BEZ_LMCR][0];
                self.bez_eq[BEZ_LMCR][0] = self.bez_eq[BEZ_LMBR][0];
                self.bez_eq[BEZ_LMBR][0] = self.bez_eq[BEZ_LMAR][0] * (0.5 - l_mderez * 0.082);
                self.bez_eq[BEZ_LMAR][0] = 0.0;
                self.bez_eq[BEZ_L_MCYCLE][0] = 0.0;
            }
            x_ = self.bez_eq[BEZ_L_MCYCLE][0];
            let mut bass_l: f64 =
                self.bez_eq[BEZ_LMCL][0] + self.bez_eq[BEZ_LMDL][0] * (1.0 - x_) * (1.0 - x_);
            bass_l += self.bez_eq[BEZ_LMCL][0] * 2.0 * (1.0 - x_) * x_
                + self.bez_eq[BEZ_LMBL][0] * x_ * x_;
            bass_l *= self.bezier[BEZIER_LOW_Q];
            lmid_l -= bass_l;
            let mut bass_r: f64 =
                self.bez_eq[BEZ_LMCR][0] + self.bez_eq[BEZ_LMDR][0] * (1.0 - x_) * (1.0 - x_);
            bass_r += self.bez_eq[BEZ_LMCR][0] * 2.0 * (1.0 - x_) * x_
                + self.bez_eq[BEZ_LMBR][0] * x_ * x_;
            bass_r *= self.bezier[BEZIER_LOW_Q];
            lmid_r -= bass_r;
            input_sample_l = high_l * self.bezier[BEZIER_HIGH]
                + hmid_l * self.bezier[BEZIER_HMID]
                + lmid_l * self.bezier[BEZIER_LMID]
                + bass_l * self.bezier[BEZIER_BASS];
            input_sample_r = high_r * self.bezier[BEZIER_HIGH]
                + hmid_r * self.bezier[BEZIER_HMID]
                + lmid_r * self.bezier[BEZIER_LMID]
                + bass_r * self.bezier[BEZIER_BASS];
            if !comp_bypass {
                let dry_comp_l: f64 = input_sample_l;
                let dry_comp_r: f64 = input_sample_r;
                if compress {
                    input_sample_l *= self.bez_comp_[BEZ_COMP] / bez_thresh;
                    input_sample_r *= self.bez_comp_[BEZ_COMP] / bez_thresh;
                } else {
                    input_sample_l /= bez_thresh;
                    input_sample_r /= bez_thresh;
                }
                let ctrl: f64 = f64::min(
                    f64::max(f64::abs(input_sample_l), f64::abs(input_sample_r)),
                    sqr_thresh * self.bez_comp_[BEZ_COMP] * 0.6180339887498949,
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
                if compress {
                    input_sample_l =
                        input_sample_l * (1.0 - inv_dry) * self.bez_comp_[BEZ_COMP] * bez_thresh;
                    input_sample_l = input_sample_l.clamp(-2.305929007734908, 2.305929007734908);
                    let mut addtwo: f64 = input_sample_l * input_sample_l;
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
                    input_sample_l +=
                        dry_comp_l * inv_dry * (1.0 - self.bez_comp_[BEZ_COMP] * (1.0 - inv_dry));
                    input_sample_r =
                        input_sample_r * (1.0 - inv_dry) * self.bez_comp_[BEZ_COMP] * bez_thresh;
                    input_sample_r = input_sample_r.clamp(-2.305929007734908, 2.305929007734908);
                    addtwo = input_sample_r * input_sample_r;
                    empower = input_sample_r * addtwo;
                    input_sample_r -= empower / 6.0;
                    empower *= addtwo;
                    input_sample_r += empower / 69.0;
                    empower *= addtwo;
                    input_sample_r -= empower / 2530.08;
                    empower *= addtwo;
                    input_sample_r += empower / 224985.6;
                    empower *= addtwo;
                    input_sample_r -= empower / f64::from(9979200.0f32);
                    input_sample_r +=
                        dry_comp_r * inv_dry * (1.0 - self.bez_comp_[BEZ_COMP] * (1.0 - inv_dry));
                } else {
                    input_sample_l = input_sample_l / (0.1 + bez_thresh) * (1.0 - inv_dry)
                        / self.bez_comp_[BEZ_COMP];
                    input_sample_l = input_sample_l.clamp(-2.305929007734908, 2.305929007734908);
                    let mut addtwo: f64 = input_sample_l * input_sample_l;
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
                    input_sample_l +=
                        dry_comp_l * inv_dry * (1.0 - self.bez_comp_[BEZ_COMP] * (1.0 - inv_dry));
                    input_sample_r = input_sample_r / (0.1 + bez_thresh) * (1.0 - inv_dry)
                        / self.bez_comp_[BEZ_COMP];
                    input_sample_r = input_sample_r.clamp(-2.305929007734908, 2.305929007734908);
                    addtwo = input_sample_r * input_sample_r;
                    empower = input_sample_r * addtwo;
                    input_sample_r -= empower / 6.0;
                    empower *= addtwo;
                    input_sample_r += empower / 69.0;
                    empower *= addtwo;
                    input_sample_r -= empower / 2530.08;
                    empower *= addtwo;
                    input_sample_r += empower / 224985.6;
                    empower *= addtwo;
                    input_sample_r -= empower / f64::from(9979200.0f32);
                    input_sample_r +=
                        dry_comp_r * inv_dry * (1.0 - self.bez_comp_[BEZ_COMP] * (1.0 - inv_dry));
                }
            }
            high_l = input_sample_l;
            high_r = input_sample_r;
            self.bez_eq[BEZ_H_MCYCLE][1] += h_mderez;
            self.bez_eq[BEZ_HMAL][1] += high_l * h_mderez;
            self.bez_eq[BEZ_HMAR][1] += high_r * h_mderez;
            if self.bez_eq[BEZ_H_MCYCLE][1] > h_mtrim {
                self.bez_eq[BEZ_HMDL][1] = self.bez_eq[BEZ_HMCL][1];
                self.bez_eq[BEZ_HMCL][1] = self.bez_eq[BEZ_HMBL][1];
                self.bez_eq[BEZ_HMBL][1] = self.bez_eq[BEZ_HMAL][1] * (0.5 - h_mderez * 0.082);
                self.bez_eq[BEZ_HMAL][1] = 0.0;
                self.bez_eq[BEZ_HMDR][1] = self.bez_eq[BEZ_HMCR][1];
                self.bez_eq[BEZ_HMCR][1] = self.bez_eq[BEZ_HMBR][1];
                self.bez_eq[BEZ_HMBR][1] = self.bez_eq[BEZ_HMAR][1] * (0.5 - h_mderez * 0.082);
                self.bez_eq[BEZ_HMAR][1] = 0.0;
                self.bez_eq[BEZ_H_MCYCLE][1] = 0.0;
            }
            x_ = self.bez_eq[BEZ_H_MCYCLE][1];
            hmid_l = self.bez_eq[BEZ_HMCL][1] + self.bez_eq[BEZ_HMDL][1] * (1.0 - x_) * (1.0 - x_);
            hmid_l += self.bez_eq[BEZ_HMCL][1] * 2.0 * (1.0 - x_) * x_
                + self.bez_eq[BEZ_HMBL][1] * x_ * x_;
            hmid_l *= self.bezier[BEZIER_HIGH_Q];
            high_l -= hmid_l;
            hmid_r = self.bez_eq[BEZ_HMCR][1] + self.bez_eq[BEZ_HMDR][1] * (1.0 - x_) * (1.0 - x_);
            hmid_r += self.bez_eq[BEZ_HMCR][1] * 2.0 * (1.0 - x_) * x_
                + self.bez_eq[BEZ_HMBR][1] * x_ * x_;
            hmid_r *= self.bezier[BEZIER_HIGH_Q];
            high_r -= hmid_r;
            self.bez_eq[BEZ_MCYCLE][1] += mderez;
            self.bez_eq[BEZ_MAL][1] += hmid_l * mderez;
            self.bez_eq[BEZ_MAR][1] += hmid_r * mderez;
            if self.bez_eq[BEZ_MCYCLE][1] > mtrim {
                self.bez_eq[BEZ_MDL][1] = self.bez_eq[BEZ_MCL][1];
                self.bez_eq[BEZ_MCL][1] = self.bez_eq[BEZ_MBL][1];
                self.bez_eq[BEZ_MBL][1] = self.bez_eq[BEZ_MAL][1] * (0.5 - mderez * 0.082);
                self.bez_eq[BEZ_MAL][1] = 0.0;
                self.bez_eq[BEZ_MDR][1] = self.bez_eq[BEZ_MCR][1];
                self.bez_eq[BEZ_MCR][1] = self.bez_eq[BEZ_MBR][1];
                self.bez_eq[BEZ_MBR][1] = self.bez_eq[BEZ_MAR][1] * (0.5 - mderez * 0.082);
                self.bez_eq[BEZ_MAR][1] = 0.0;
                self.bez_eq[BEZ_MCYCLE][1] = 0.0;
            }
            x_ = self.bez_eq[BEZ_MCYCLE][1];
            lmid_l = self.bez_eq[BEZ_MCL][1] + self.bez_eq[BEZ_MDL][1] * (1.0 - x_) * (1.0 - x_);
            lmid_l +=
                self.bez_eq[BEZ_MCL][1] * 2.0 * (1.0 - x_) * x_ + self.bez_eq[BEZ_MBL][1] * x_ * x_;
            lmid_l *= self.bezier[BEZIER_MID_Q];
            hmid_l -= lmid_l;
            lmid_r = self.bez_eq[BEZ_MCR][1] + self.bez_eq[BEZ_MDR][1] * (1.0 - x_) * (1.0 - x_);
            lmid_r +=
                self.bez_eq[BEZ_MCR][1] * 2.0 * (1.0 - x_) * x_ + self.bez_eq[BEZ_MBR][1] * x_ * x_;
            lmid_r *= self.bezier[BEZIER_MID_Q];
            hmid_r -= lmid_r;
            self.bez_eq[BEZ_L_MCYCLE][1] += l_mderez;
            self.bez_eq[BEZ_LMAL][1] += lmid_l * l_mderez;
            self.bez_eq[BEZ_LMAR][1] += lmid_r * l_mderez;
            if self.bez_eq[BEZ_L_MCYCLE][1] > l_mtrim {
                self.bez_eq[BEZ_LMDL][1] = self.bez_eq[BEZ_LMCL][1];
                self.bez_eq[BEZ_LMCL][1] = self.bez_eq[BEZ_LMBL][1];
                self.bez_eq[BEZ_LMBL][1] = self.bez_eq[BEZ_LMAL][1] * (0.5 - l_mderez * 0.082);
                self.bez_eq[BEZ_LMAL][1] = 0.0;
                self.bez_eq[BEZ_LMDR][1] = self.bez_eq[BEZ_LMCR][1];
                self.bez_eq[BEZ_LMCR][1] = self.bez_eq[BEZ_LMBR][1];
                self.bez_eq[BEZ_LMBR][1] = self.bez_eq[BEZ_LMAR][1] * (0.5 - l_mderez * 0.082);
                self.bez_eq[BEZ_LMAR][1] = 0.0;
                self.bez_eq[BEZ_L_MCYCLE][1] = 0.0;
            }
            x_ = self.bez_eq[BEZ_L_MCYCLE][1];
            bass_l = self.bez_eq[BEZ_LMCL][1] + self.bez_eq[BEZ_LMDL][1] * (1.0 - x_) * (1.0 - x_);
            bass_l += self.bez_eq[BEZ_LMCL][1] * 2.0 * (1.0 - x_) * x_
                + self.bez_eq[BEZ_LMBL][1] * x_ * x_;
            bass_l *= self.bezier[BEZIER_LOW_Q];
            lmid_l -= bass_l;
            bass_r = self.bez_eq[BEZ_LMCR][1] + self.bez_eq[BEZ_LMDR][1] * (1.0 - x_) * (1.0 - x_);
            bass_r += self.bez_eq[BEZ_LMCR][1] * 2.0 * (1.0 - x_) * x_
                + self.bez_eq[BEZ_LMBR][1] * x_ * x_;
            bass_r *= self.bezier[BEZIER_LOW_Q];
            lmid_r -= bass_r;
            input_sample_l = high_l * self.bezier[BEZIER_HIGH]
                + hmid_l * self.bezier[BEZIER_HMID]
                + lmid_l * self.bezier[BEZIER_LMID]
                + bass_l * self.bezier[BEZIER_BASS];
            input_sample_r = high_r * self.bezier[BEZIER_HIGH]
                + hmid_r * self.bezier[BEZIER_HMID]
                + lmid_r * self.bezier[BEZIER_LMID]
                + bass_r * self.bezier[BEZIER_BASS];
            if !tape_bypass {
                input_sample_l *= self.bezier[BEZIER_MORE];
                let mut bip_delta: f64 = input_sample_l;
                if input_sample_l != 0.0 {
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_l *= 1.27;
                    let weave = f64::sqrt(f64::abs(input_sample_l));
                    let mut spiral: f64 = input_sample_l * weave;
                    let mut x_: f64 = spiral;
                    x_ *= x_;
                    let mut temp: f64 = spiral * x_;
                    spiral -= temp * 0.16666666666666666;
                    temp *= x_;
                    spiral += temp * 0.008333333333333333;
                    temp *= x_;
                    spiral -= temp * 0.0001984126984126984;
                    temp *= x_;
                    spiral += temp * 2.7557319223985893e-06;
                    temp *= x_;
                    spiral -= temp * 2.505210838544172e-08;
                    temp *= x_;
                    spiral += temp * 1.6059043836821613e-10;
                    temp *= x_;
                    spiral -= temp * 7.647163731819816e-13;
                    temp *= x_;
                    spiral += temp * 2.8114572543455206e-15;
                    temp *= x_;
                    spiral -= temp * 8.22063524662433e-18;
                    temp *= x_;
                    spiral += temp * 1.957294106339126e-20;
                    input_sample_l = spiral / weave;
                }
                self.bip[BIP_DV_AA] = bip_delta - input_sample_l;
                self.bip[BIP_DV_AB] = self.bip[BIP_PV_AA] - self.bip[BIP_DV_AA];
                self.bip[BIP_PV_AA] = self.bip[BIP_DV_AA];
                self.bip[BIP_DV_AC] = self.bip[BIP_PV_AB] - self.bip[BIP_DV_AB];
                self.bip[BIP_PV_AB] = self.bip[BIP_DV_AB];
                self.bip[BIP_DV_AD] = self.bip[BIP_PV_AC] - self.bip[BIP_DV_AC];
                self.bip[BIP_PV_AC] = self.bip[BIP_DV_AC];
                let mut bip_dv_e: f64 = self.bip[BIP_PV_AD] - self.bip[BIP_DV_AD];
                self.bip[BIP_PV_AD] = self.bip[BIP_DV_AD];
                input_sample_l *= 1.0
                    + f64::abs(self.bip[BIP_DV_AC]) * 0.0618
                    + f64::abs(self.bip[BIP_DV_AD]) * -0.05982
                    + f64::abs(bip_dv_e) * 0.0206;
                input_sample_r *= self.bezier[BEZIER_MORE];
                bip_delta = input_sample_r;
                if input_sample_r != 0.0 {
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    input_sample_r *= 1.27;
                    let weave = f64::sqrt(f64::abs(input_sample_r));
                    let mut spiral: f64 = input_sample_r * weave;
                    let mut x_: f64 = spiral;
                    x_ *= x_;
                    let mut temp: f64 = spiral * x_;
                    spiral -= temp * 0.16666666666666666;
                    temp *= x_;
                    spiral += temp * 0.008333333333333333;
                    temp *= x_;
                    spiral -= temp * 0.0001984126984126984;
                    temp *= x_;
                    spiral += temp * 2.7557319223985893e-06;
                    temp *= x_;
                    spiral -= temp * 2.505210838544172e-08;
                    temp *= x_;
                    spiral += temp * 1.6059043836821613e-10;
                    temp *= x_;
                    spiral -= temp * 7.647163731819816e-13;
                    temp *= x_;
                    spiral += temp * 2.8114572543455206e-15;
                    temp *= x_;
                    spiral -= temp * 8.22063524662433e-18;
                    temp *= x_;
                    spiral += temp * 1.957294106339126e-20;
                    input_sample_r = spiral / weave;
                }
                self.bip[BIP_DV_BA] = bip_delta - input_sample_r;
                self.bip[BIP_DV_BB] = self.bip[BIP_PV_BA] - self.bip[BIP_DV_BA];
                self.bip[BIP_PV_BA] = self.bip[BIP_DV_BA];
                self.bip[BIP_DV_BC] = self.bip[BIP_PV_BB] - self.bip[BIP_DV_BB];
                self.bip[BIP_PV_BB] = self.bip[BIP_DV_BB];
                self.bip[BIP_DV_BD] = self.bip[BIP_PV_BC] - self.bip[BIP_DV_BC];
                self.bip[BIP_PV_BC] = self.bip[BIP_DV_BC];
                bip_dv_e = self.bip[BIP_PV_BD] - self.bip[BIP_DV_BD];
                self.bip[BIP_PV_BD] = self.bip[BIP_DV_BD];
                input_sample_r *= 1.0
                    + f64::abs(self.bip[BIP_DV_BC]) * 0.0618
                    + f64::abs(self.bip[BIP_DV_BD]) * -0.05982
                    + f64::abs(bip_dv_e) * 0.0206;
            }
            high_l = input_sample_l;
            high_r = input_sample_r;
            self.bez_eq[BEZ_H_MCYCLE][2] += h_mderez;
            self.bez_eq[BEZ_HMAL][2] += high_l * h_mderez;
            self.bez_eq[BEZ_HMAR][2] += high_r * h_mderez;
            if self.bez_eq[BEZ_H_MCYCLE][2] > h_mtrim {
                self.bez_eq[BEZ_HMDL][2] = self.bez_eq[BEZ_HMCL][2];
                self.bez_eq[BEZ_HMCL][2] = self.bez_eq[BEZ_HMBL][2];
                self.bez_eq[BEZ_HMBL][2] = self.bez_eq[BEZ_HMAL][2] * (0.5 - h_mderez * 0.082);
                self.bez_eq[BEZ_HMAL][2] = 0.0;
                self.bez_eq[BEZ_HMDR][2] = self.bez_eq[BEZ_HMCR][2];
                self.bez_eq[BEZ_HMCR][2] = self.bez_eq[BEZ_HMBR][2];
                self.bez_eq[BEZ_HMBR][2] = self.bez_eq[BEZ_HMAR][2] * (0.5 - h_mderez * 0.082);
                self.bez_eq[BEZ_HMAR][2] = 0.0;
                self.bez_eq[BEZ_H_MCYCLE][2] = 0.0;
            }
            x_ = self.bez_eq[BEZ_H_MCYCLE][2];
            hmid_l = self.bez_eq[BEZ_HMCL][2] + self.bez_eq[BEZ_HMDL][2] * (1.0 - x_) * (1.0 - x_);
            hmid_l += self.bez_eq[BEZ_HMCL][2] * 2.0 * (1.0 - x_) * x_
                + self.bez_eq[BEZ_HMBL][2] * x_ * x_;
            hmid_l *= self.bezier[BEZIER_HIGH_Q];
            high_l -= hmid_l;
            hmid_r = self.bez_eq[BEZ_HMCR][2] + self.bez_eq[BEZ_HMDR][2] * (1.0 - x_) * (1.0 - x_);
            hmid_r += self.bez_eq[BEZ_HMCR][2] * 2.0 * (1.0 - x_) * x_
                + self.bez_eq[BEZ_HMBR][2] * x_ * x_;
            hmid_r *= self.bezier[BEZIER_HIGH_Q];
            high_r -= hmid_r;
            self.bez_eq[BEZ_MCYCLE][2] += mderez;
            self.bez_eq[BEZ_MAL][2] += hmid_l * mderez;
            self.bez_eq[BEZ_MAR][2] += hmid_r * mderez;
            if self.bez_eq[BEZ_MCYCLE][2] > mtrim {
                self.bez_eq[BEZ_MDL][2] = self.bez_eq[BEZ_MCL][2];
                self.bez_eq[BEZ_MCL][2] = self.bez_eq[BEZ_MBL][2];
                self.bez_eq[BEZ_MBL][2] = self.bez_eq[BEZ_MAL][2] * (0.5 - mderez * 0.082);
                self.bez_eq[BEZ_MAL][2] = 0.0;
                self.bez_eq[BEZ_MDR][2] = self.bez_eq[BEZ_MCR][2];
                self.bez_eq[BEZ_MCR][2] = self.bez_eq[BEZ_MBR][2];
                self.bez_eq[BEZ_MBR][2] = self.bez_eq[BEZ_MAR][2] * (0.5 - mderez * 0.082);
                self.bez_eq[BEZ_MAR][2] = 0.0;
                self.bez_eq[BEZ_MCYCLE][2] = 0.0;
            }
            x_ = self.bez_eq[BEZ_MCYCLE][2];
            lmid_l = self.bez_eq[BEZ_MCL][2] + self.bez_eq[BEZ_MDL][2] * (1.0 - x_) * (1.0 - x_);
            lmid_l +=
                self.bez_eq[BEZ_MCL][2] * 2.0 * (1.0 - x_) * x_ + self.bez_eq[BEZ_MBL][2] * x_ * x_;
            lmid_l *= self.bezier[BEZIER_MID_Q];
            hmid_l -= lmid_l;
            lmid_r = self.bez_eq[BEZ_MCR][2] + self.bez_eq[BEZ_MDR][2] * (1.0 - x_) * (1.0 - x_);
            lmid_r +=
                self.bez_eq[BEZ_MCR][2] * 2.0 * (1.0 - x_) * x_ + self.bez_eq[BEZ_MBR][2] * x_ * x_;
            lmid_r *= self.bezier[BEZIER_MID_Q];
            hmid_r -= lmid_r;
            self.bez_eq[BEZ_L_MCYCLE][2] += l_mderez;
            self.bez_eq[BEZ_LMAL][2] += lmid_l * l_mderez;
            self.bez_eq[BEZ_LMAR][2] += lmid_r * l_mderez;
            if self.bez_eq[BEZ_L_MCYCLE][2] > l_mtrim {
                self.bez_eq[BEZ_LMDL][2] = self.bez_eq[BEZ_LMCL][2];
                self.bez_eq[BEZ_LMCL][2] = self.bez_eq[BEZ_LMBL][2];
                self.bez_eq[BEZ_LMBL][2] = self.bez_eq[BEZ_LMAL][2] * (0.5 - l_mderez * 0.082);
                self.bez_eq[BEZ_LMAL][2] = 0.0;
                self.bez_eq[BEZ_LMDR][2] = self.bez_eq[BEZ_LMCR][2];
                self.bez_eq[BEZ_LMCR][2] = self.bez_eq[BEZ_LMBR][2];
                self.bez_eq[BEZ_LMBR][2] = self.bez_eq[BEZ_LMAR][2] * (0.5 - l_mderez * 0.082);
                self.bez_eq[BEZ_LMAR][2] = 0.0;
                self.bez_eq[BEZ_L_MCYCLE][2] = 0.0;
            }
            x_ = self.bez_eq[BEZ_L_MCYCLE][2];
            bass_l = self.bez_eq[BEZ_LMCL][2] + self.bez_eq[BEZ_LMDL][2] * (1.0 - x_) * (1.0 - x_);
            bass_l += self.bez_eq[BEZ_LMCL][2] * 2.0 * (1.0 - x_) * x_
                + self.bez_eq[BEZ_LMBL][2] * x_ * x_;
            bass_l *= self.bezier[BEZIER_LOW_Q];
            lmid_l -= bass_l;
            bass_r = self.bez_eq[BEZ_LMCR][2] + self.bez_eq[BEZ_LMDR][2] * (1.0 - x_) * (1.0 - x_);
            bass_r += self.bez_eq[BEZ_LMCR][2] * 2.0 * (1.0 - x_) * x_
                + self.bez_eq[BEZ_LMBR][2] * x_ * x_;
            bass_r *= self.bezier[BEZIER_LOW_Q];
            lmid_r -= bass_r;
            input_sample_l = high_l * self.bezier[BEZIER_HIGH]
                + hmid_l * self.bezier[BEZIER_HMID]
                + lmid_l * self.bezier[BEZIER_LMID]
                + bass_l * self.bezier[BEZIER_BASS];
            input_sample_r = high_r * self.bezier[BEZIER_HIGH]
                + hmid_r * self.bezier[BEZIER_HMID]
                + lmid_r * self.bezier[BEZIER_LMID]
                + bass_r * self.bezier[BEZIER_BASS];
            if self.bezier[BEZIER_H_FREQ] > 0.0 {
                let mut low_sample_l: f64 = input_sample_l;
                let mut low_sample_r: f64 = input_sample_r;
                {
                    let mut count: i32 = 0;
                    while count < hpoles {
                        self.iir_h_angle_l[count as usize] = self.iir_h_angle_l[count as usize]
                            * (1.0 - self.bezier[BEZIER_H_FREQ])
                            + (low_sample_l - self.iir_h_position_l[count as usize])
                                * self.bezier[BEZIER_H_FREQ];
                        low_sample_l = (self.iir_h_position_l[count as usize]
                            + self.iir_h_angle_l[count as usize] * self.bezier[BEZIER_H_FREQ])
                            * (1.0 - self.bezier[BEZIER_H_FREQ])
                            + low_sample_l * self.bezier[BEZIER_H_FREQ];
                        self.iir_h_position_l[count as usize] = (self.iir_h_position_l
                            [count as usize]
                            + self.iir_h_angle_l[count as usize] * self.bezier[BEZIER_H_FREQ])
                            * (1.0 - self.bezier[BEZIER_H_FREQ])
                            + low_sample_l * self.bezier[BEZIER_H_FREQ];
                        input_sample_l -= low_sample_l * (1.0 / f64::from(hpoles));
                        self.iir_h_angle_r[count as usize] = self.iir_h_angle_r[count as usize]
                            * (1.0 - self.bezier[BEZIER_H_FREQ])
                            + (low_sample_r - self.iir_h_position_r[count as usize])
                                * self.bezier[BEZIER_H_FREQ];
                        low_sample_r = (self.iir_h_position_r[count as usize]
                            + self.iir_h_angle_r[count as usize] * self.bezier[BEZIER_H_FREQ])
                            * (1.0 - self.bezier[BEZIER_H_FREQ])
                            + low_sample_r * self.bezier[BEZIER_H_FREQ];
                        self.iir_h_position_r[count as usize] = (self.iir_h_position_r
                            [count as usize]
                            + self.iir_h_angle_r[count as usize] * self.bezier[BEZIER_H_FREQ])
                            * (1.0 - self.bezier[BEZIER_H_FREQ])
                            + low_sample_r * self.bezier[BEZIER_H_FREQ];
                        input_sample_r -= low_sample_r * (1.0 / f64::from(hpoles));
                        count += 1;
                    }
                }
                self.h_bypass = false;
            } else if !self.h_bypass {
                self.h_bypass = true;
                for count in 0i32..29 {
                    self.iir_h_position_l[count as usize] = 0.0;
                    self.iir_h_angle_l[count as usize] = 0.0;
                    self.iir_h_position_r[count as usize] = 0.0;
                    self.iir_h_angle_r[count as usize] = 0.0;
                }
            }
            if self.bezier[BEZIER_L_FREQ] < 1.0 {
                {
                    let mut count: i32 = 0;
                    while count < lpoles {
                        self.iir_l_angle_l[count as usize] = self.iir_l_angle_l[count as usize]
                            * (1.0 - self.bezier[BEZIER_L_FREQ])
                            + (input_sample_l - self.iir_l_position_l[count as usize])
                                * self.bezier[BEZIER_L_FREQ];
                        input_sample_l = (self.iir_l_position_l[count as usize]
                            + self.iir_l_angle_l[count as usize] * self.bezier[BEZIER_L_FREQ])
                            * (1.0 - self.bezier[BEZIER_L_FREQ])
                            + input_sample_l * self.bezier[BEZIER_L_FREQ];
                        self.iir_l_position_l[count as usize] = (self.iir_l_position_l
                            [count as usize]
                            + self.iir_l_angle_l[count as usize] * self.bezier[BEZIER_L_FREQ])
                            * (1.0 - self.bezier[BEZIER_L_FREQ])
                            + input_sample_l * self.bezier[BEZIER_L_FREQ];
                        self.iir_l_angle_r[count as usize] = self.iir_l_angle_r[count as usize]
                            * (1.0 - self.bezier[BEZIER_L_FREQ])
                            + (input_sample_r - self.iir_l_position_r[count as usize])
                                * self.bezier[BEZIER_L_FREQ];
                        input_sample_r = (self.iir_l_position_r[count as usize]
                            + self.iir_l_angle_r[count as usize] * self.bezier[BEZIER_L_FREQ])
                            * (1.0 - self.bezier[BEZIER_L_FREQ])
                            + input_sample_r * self.bezier[BEZIER_L_FREQ];
                        self.iir_l_position_r[count as usize] = (self.iir_l_position_r
                            [count as usize]
                            + self.iir_l_angle_r[count as usize] * self.bezier[BEZIER_L_FREQ])
                            * (1.0 - self.bezier[BEZIER_L_FREQ])
                            + input_sample_r * self.bezier[BEZIER_L_FREQ];
                        count += 1;
                    }
                }
                self.l_bypass = false;
            } else if !self.l_bypass {
                self.l_bypass = true;
                for count in 0i32..29 {
                    self.iir_l_position_l[count as usize] = 0.0;
                    self.iir_l_angle_l[count as usize] = 0.0;
                    self.iir_l_position_r[count as usize] = 0.0;
                    self.iir_l_angle_r[count as usize] = 0.0;
                }
            }
            input_sample_l *= self.bezier[BEZIER_GAIN_L];
            input_sample_r *= self.bezier[BEZIER_GAIN_R];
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
                self.bip[BIP_DV_LA] = dry_l - input_sample_l;
                self.bip[BIP_DV_LB] = self.bip[BIP_PV_LA] - self.bip[BIP_DV_LA];
                self.bip[BIP_PV_LA] = self.bip[BIP_DV_LA];
                self.bip[BIP_DV_LC] = self.bip[BIP_PV_LB] - self.bip[BIP_DV_LB];
                self.bip[BIP_PV_LB] = self.bip[BIP_DV_LB];
                self.bip[BIP_DV_LD] = self.bip[BIP_PV_LC] - self.bip[BIP_DV_LC];
                self.bip[BIP_PV_LC] = self.bip[BIP_DV_LC];
                let mut bip_dv_e: f64 = self.bip[BIP_PV_LD] - self.bip[BIP_DV_LD];
                self.bip[BIP_PV_LD] = self.bip[BIP_DV_LD];
                input_sample_l *= 1.0
                    + f64::abs(self.bip[BIP_DV_LC]) * 0.0618
                    + f64::abs(self.bip[BIP_DV_LD]) * -0.05982
                    + f64::abs(bip_dv_e) * 0.0206;
                let dry_r: f64 = input_sample_r;
                if input_sample_r > 1.0 {
                    input_sample_r = 1.0;
                } else if input_sample_r > 0.0 {
                    input_sample_r = -f64::exp_m1(f64::ln_1p(-input_sample_r) * 1.618033988749895);
                }
                if input_sample_r < -1.0 {
                    input_sample_r = -1.0;
                } else if input_sample_r < 0.0 {
                    input_sample_r = f64::exp_m1(f64::ln_1p(input_sample_r) * 1.618033988749895);
                }
                self.bip[BIP_DV_RA] = dry_r - input_sample_r;
                self.bip[BIP_DV_RB] = self.bip[BIP_PV_RA] - self.bip[BIP_DV_RA];
                self.bip[BIP_PV_RA] = self.bip[BIP_DV_RA];
                self.bip[BIP_DV_RC] = self.bip[BIP_PV_RB] - self.bip[BIP_DV_RB];
                self.bip[BIP_PV_RB] = self.bip[BIP_DV_RB];
                self.bip[BIP_DV_RD] = self.bip[BIP_PV_RC] - self.bip[BIP_DV_RC];
                self.bip[BIP_PV_RC] = self.bip[BIP_DV_RC];
                bip_dv_e = self.bip[BIP_PV_RD] - self.bip[BIP_DV_RD];
                self.bip[BIP_PV_RD] = self.bip[BIP_DV_RD];
                input_sample_r *= 1.0
                    + f64::abs(self.bip[BIP_DV_RC]) * 0.0618
                    + f64::abs(self.bip[BIP_DV_RD]) * -0.05982
                    + f64::abs(bip_dv_e) * 0.0206;
                if plugin_mode > f64::from(0.0f32) {
                    input_sample_l =
                        input_sample_l * (1.0 - plugin_mode * 2.0) + dry_l * (plugin_mode * 2.0);
                    input_sample_r =
                        input_sample_r * (1.0 - plugin_mode * 2.0) + dry_r * (plugin_mode * 2.0);
                }
            }
            [*left_sample, *right_sample] = self
                .noise
                .output_decorrelated([input_sample_l, input_sample_r], precision);
        }
    }
}
