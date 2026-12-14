//! DubSub · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "DubSub",
    "rsdbsb",
    &[
        Parameter::new("TGrind", 0.9),
        Parameter::new("Grd/Out", 0.5).linear(-1.0, 1.0),
        Parameter::new("XOver", 0.74),
        Parameter::new("BsDrive", 1.0),
        Parameter::new("BsVoice", 0.95),
        Parameter::new("BassOut", 0.5).linear(-1.0, 1.0),
        Parameter::new("SbDrive", 0.2),
        Parameter::new("SbVoice", 0.2),
        Parameter::new("SubOut", 0.5).linear(-1.0, 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    iir_drive_sample_al: f64,
    iir_drive_sample_bl: f64,
    iir_drive_sample_cl: f64,
    iir_drive_sample_dl: f64,
    iir_drive_sample_el: f64,
    iir_drive_sample_fl: f64,
    iir_drive_sample_ar: f64,
    iir_drive_sample_br: f64,
    iir_drive_sample_cr: f64,
    iir_drive_sample_dr: f64,
    iir_drive_sample_er: f64,
    iir_drive_sample_fr: f64,
    flip: bool,
    bflip: i32,
    was_negative_l: bool,
    sub_octave_l: bool,
    was_negative_r: bool,
    sub_octave_r: bool,
    iir_head_bump_al: f64,
    iir_head_bump_bl: f64,
    iir_head_bump_cl: f64,
    iir_head_bump_ar: f64,
    iir_head_bump_br: f64,
    iir_head_bump_cr: f64,
    iir_sub_bump_al: f64,
    iir_sub_bump_bl: f64,
    iir_sub_bump_cl: f64,
    iir_sub_bump_ar: f64,
    iir_sub_bump_br: f64,
    iir_sub_bump_cr: f64,
    last_head_bump_l: f64,
    last_sub_bump_l: f64,
    last_head_bump_r: f64,
    last_sub_bump_r: f64,
    iir_sample_al: f64,
    iir_sample_bl: f64,
    iir_sample_cl: f64,
    iir_sample_dl: f64,
    iir_sample_el: f64,
    iir_sample_fl: f64,
    iir_sample_gl: f64,
    iir_sample_hl: f64,
    iir_sample_il: f64,
    iir_sample_jl: f64,
    iir_sample_kl: f64,
    iir_sample_ll: f64,
    iir_sample_ml: f64,
    iir_sample_nl: f64,
    iir_sample_ol: f64,
    iir_sample_pl: f64,
    iir_sample_ql: f64,
    iir_sample_rl: f64,
    iir_sample_sl: f64,
    iir_sample_tl: f64,
    iir_sample_ul: f64,
    iir_sample_vl: f64,
    iir_sample_wl: f64,
    iir_sample_xl: f64,
    iir_sample_yl: f64,
    iir_sample_zl: f64,
    iir_sample_ar: f64,
    iir_sample_br: f64,
    iir_sample_cr: f64,
    iir_sample_dr: f64,
    iir_sample_er: f64,
    iir_sample_fr: f64,
    iir_sample_gr: f64,
    iir_sample_hr: f64,
    iir_sample_ir: f64,
    iir_sample_jr: f64,
    iir_sample_kr: f64,
    iir_sample_lr: f64,
    iir_sample_mr: f64,
    iir_sample_nr: f64,
    iir_sample_or: f64,
    iir_sample_pr: f64,
    iir_sample_qr: f64,
    iir_sample_rr: f64,
    iir_sample_sr: f64,
    iir_sample_tr: f64,
    iir_sample_ur: f64,
    iir_sample_vr: f64,
    iir_sample_wr: f64,
    iir_sample_xr: f64,
    iir_sample_yr: f64,
    iir_sample_zr: f64,
    osc_gate_l: f64,
    osc_gate_r: f64,
    noise: crate::noise::Stereo,
    noisesource_l: i32,
    noisesource_r: i32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            iir_drive_sample_al: 0.0,
            iir_drive_sample_bl: 0.0,
            iir_drive_sample_cl: 0.0,
            iir_drive_sample_dl: 0.0,
            iir_drive_sample_el: 0.0,
            iir_drive_sample_fl: 0.0,
            iir_drive_sample_ar: 0.0,
            iir_drive_sample_br: 0.0,
            iir_drive_sample_cr: 0.0,
            iir_drive_sample_dr: 0.0,
            iir_drive_sample_er: 0.0,
            iir_drive_sample_fr: 0.0,
            flip: false,
            bflip: 0,
            was_negative_l: false,
            sub_octave_l: false,
            was_negative_r: false,
            sub_octave_r: false,
            iir_head_bump_al: 0.0,
            iir_head_bump_bl: 0.0,
            iir_head_bump_cl: 0.0,
            iir_head_bump_ar: 0.0,
            iir_head_bump_br: 0.0,
            iir_head_bump_cr: 0.0,
            iir_sub_bump_al: 0.0,
            iir_sub_bump_bl: 0.0,
            iir_sub_bump_cl: 0.0,
            iir_sub_bump_ar: 0.0,
            iir_sub_bump_br: 0.0,
            iir_sub_bump_cr: 0.0,
            last_head_bump_l: 0.0,
            last_sub_bump_l: 0.0,
            last_head_bump_r: 0.0,
            last_sub_bump_r: 0.0,
            iir_sample_al: 0.0,
            iir_sample_bl: 0.0,
            iir_sample_cl: 0.0,
            iir_sample_dl: 0.0,
            iir_sample_el: 0.0,
            iir_sample_fl: 0.0,
            iir_sample_gl: 0.0,
            iir_sample_hl: 0.0,
            iir_sample_il: 0.0,
            iir_sample_jl: 0.0,
            iir_sample_kl: 0.0,
            iir_sample_ll: 0.0,
            iir_sample_ml: 0.0,
            iir_sample_nl: 0.0,
            iir_sample_ol: 0.0,
            iir_sample_pl: 0.0,
            iir_sample_ql: 0.0,
            iir_sample_rl: 0.0,
            iir_sample_sl: 0.0,
            iir_sample_tl: 0.0,
            iir_sample_ul: 0.0,
            iir_sample_vl: 0.0,
            iir_sample_wl: 0.0,
            iir_sample_xl: 0.0,
            iir_sample_yl: 0.0,
            iir_sample_zl: 0.0,
            iir_sample_ar: 0.0,
            iir_sample_br: 0.0,
            iir_sample_cr: 0.0,
            iir_sample_dr: 0.0,
            iir_sample_er: 0.0,
            iir_sample_fr: 0.0,
            iir_sample_gr: 0.0,
            iir_sample_hr: 0.0,
            iir_sample_ir: 0.0,
            iir_sample_jr: 0.0,
            iir_sample_kr: 0.0,
            iir_sample_lr: 0.0,
            iir_sample_mr: 0.0,
            iir_sample_nr: 0.0,
            iir_sample_or: 0.0,
            iir_sample_pr: 0.0,
            iir_sample_qr: 0.0,
            iir_sample_rr: 0.0,
            iir_sample_sr: 0.0,
            iir_sample_tr: 0.0,
            iir_sample_ur: 0.0,
            iir_sample_vr: 0.0,
            iir_sample_wr: 0.0,
            iir_sample_xr: 0.0,
            iir_sample_yr: 0.0,
            iir_sample_zr: 0.0,
            osc_gate_l: 1.0,
            osc_gate_r: 1.0,
            noise: crate::noise::Stereo::default(),
            noisesource_l: 0,
            noisesource_r: 850010,
        }
    }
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
        let &[control_t_grind, control_grd_out, control_x_over, control_bs_drive, control_bs_voice, control_bass_out, control_sb_drive, control_sb_voice, control_sub_out, control_dry_wet] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let driveone = f64::powf(f64::from(control_t_grind) * 3.0, 2.0);
        let driveoutput: f64 = if precision.is_single() {
            f64::from(control_grd_out) * 2.0 - 1.0
        } else {
            f64::powf(f64::from(control_grd_out), 2.0)
        };
        let iir_amount = (f64::from(control_x_over) * 0.33 + 0.1) / overallscale;
        let mut ata_lowpass_l: f64;
        let mut ata_lowpass_r: f64;
        let mut randy_l: f64;
        let mut invrandy_l: f64;
        let mut randy_r: f64;
        let mut invrandy_r: f64;
        let mut head_bump_l: f64 = 0.0;
        let mut head_bump_r: f64 = 0.0;
        let bass_gain = f64::from(control_bs_drive) * 0.1;
        let head_bump_freq = (f64::from(control_bs_voice) * 0.1 + 0.0001) / overallscale;
        let iir_bmount: f64 = head_bump_freq / 44.1;
        let alt_bmount: f64 = 1.0 - iir_bmount;
        let bass_out_gain: f64 = if precision.is_single() {
            f64::from(control_bass_out) * 2.0 - 1.0
        } else {
            f64::powf(f64::from(control_bass_out), 2.0) * 0.5
        };
        let mut sub_bump_l: f64;
        let mut sub_bump_r: f64;
        let sub_gain = f64::from(control_sb_drive) * 0.1;
        let sub_bump_freq = (f64::from(control_sb_voice) * 0.1 + 0.0001) / overallscale;
        let iir_cmount: f64 = sub_bump_freq / 44.1;
        let alt_cmount: f64 = 1.0 - iir_cmount;
        let sub_out_gain: f64 = if precision.is_single() {
            f64::from(control_sub_out) * 2.0 - 1.0
        } else {
            f64::powf(f64::from(control_sub_out), 2.0) * 0.45
        };
        let mut clamp_l: f64;
        let mut clamp_r: f64;
        let mut out: f64;
        let fuzz: f64 = 0.111;
        let wet = f64::from(control_dry_wet);
        let glitch: f64 = 0.6;
        let mut temp_sample_l: f64;
        let mut temp_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let mut input_sample_l: f64 = *left_sample;
            let mut input_sample_r: f64 = *right_sample;
            input_sample_l = crate::noise::residue(input_sample_l, &mut self.noisesource_l);
            input_sample_r = crate::noise::residue(input_sample_r, &mut self.noisesource_r);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            self.osc_gate_l += f64::abs(input_sample_l * 10.0);
            self.osc_gate_l -= 0.001;
            self.osc_gate_l = self.osc_gate_l.clamp(0.0, 1.0);
            self.osc_gate_r += f64::abs(input_sample_r * 10.0);
            self.osc_gate_r -= 0.001;
            self.osc_gate_r = self.osc_gate_r.clamp(0.0, 1.0);
            clamp_l = 1.0 - self.osc_gate_l;
            clamp_l *= 1e-05;
            clamp_r = 1.0 - self.osc_gate_r;
            clamp_r *= 1e-05;
            if self.flip {
                temp_sample_l = input_sample_l;
                self.iir_drive_sample_al =
                    self.iir_drive_sample_al * (1.0 - iir_amount) + input_sample_l * iir_amount;
                input_sample_l -= self.iir_drive_sample_al;
                self.iir_drive_sample_cl =
                    self.iir_drive_sample_cl * (1.0 - iir_amount) + input_sample_l * iir_amount;
                input_sample_l -= self.iir_drive_sample_cl;
                self.iir_drive_sample_el =
                    self.iir_drive_sample_el * (1.0 - iir_amount) + input_sample_l * iir_amount;
                input_sample_l -= self.iir_drive_sample_el;
                ata_lowpass_l = temp_sample_l - input_sample_l;
                temp_sample_r = input_sample_r;
                self.iir_drive_sample_ar =
                    self.iir_drive_sample_ar * (1.0 - iir_amount) + input_sample_r * iir_amount;
                input_sample_r -= self.iir_drive_sample_ar;
                self.iir_drive_sample_cr =
                    self.iir_drive_sample_cr * (1.0 - iir_amount) + input_sample_r * iir_amount;
                input_sample_r -= self.iir_drive_sample_cr;
                self.iir_drive_sample_er =
                    self.iir_drive_sample_er * (1.0 - iir_amount) + input_sample_r * iir_amount;
                input_sample_r -= self.iir_drive_sample_er;
                ata_lowpass_r = temp_sample_r - input_sample_r;
            } else {
                temp_sample_l = input_sample_l;
                self.iir_drive_sample_bl =
                    self.iir_drive_sample_bl * (1.0 - iir_amount) + input_sample_l * iir_amount;
                input_sample_l -= self.iir_drive_sample_bl;
                self.iir_drive_sample_dl =
                    self.iir_drive_sample_dl * (1.0 - iir_amount) + input_sample_l * iir_amount;
                input_sample_l -= self.iir_drive_sample_dl;
                self.iir_drive_sample_fl =
                    self.iir_drive_sample_fl * (1.0 - iir_amount) + input_sample_l * iir_amount;
                input_sample_l -= self.iir_drive_sample_fl;
                ata_lowpass_l = temp_sample_l - input_sample_l;
                temp_sample_r = input_sample_r;
                self.iir_drive_sample_br =
                    self.iir_drive_sample_br * (1.0 - iir_amount) + input_sample_r * iir_amount;
                input_sample_r -= self.iir_drive_sample_br;
                self.iir_drive_sample_dr =
                    self.iir_drive_sample_dr * (1.0 - iir_amount) + input_sample_r * iir_amount;
                input_sample_r -= self.iir_drive_sample_dr;
                self.iir_drive_sample_fr =
                    self.iir_drive_sample_fr * (1.0 - iir_amount) + input_sample_r * iir_amount;
                input_sample_r -= self.iir_drive_sample_fr;
                ata_lowpass_r = temp_sample_r - input_sample_r;
            }
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            out = driveone;
            while out > glitch {
                out -= glitch;
                input_sample_l -= input_sample_l
                    * (f64::abs(input_sample_l) * glitch)
                    * (f64::abs(input_sample_l) * glitch);
                input_sample_r -= input_sample_r
                    * (f64::abs(input_sample_r) * glitch)
                    * (f64::abs(input_sample_r) * glitch);
                input_sample_l *= 1.0 + glitch;
                input_sample_r *= 1.0 + glitch;
            }
            input_sample_l -= input_sample_l
                * (f64::abs(input_sample_l) * out)
                * (f64::abs(input_sample_l) * out);
            input_sample_r -= input_sample_r
                * (f64::abs(input_sample_r) * out)
                * (f64::abs(input_sample_r) * out);
            input_sample_l *= 1.0 + out;
            input_sample_r *= 1.0 + out;
            if ata_lowpass_l > 0.0 {
                if self.was_negative_l {
                    self.sub_octave_l = !self.sub_octave_l;
                }
                self.was_negative_l = false;
            } else {
                self.was_negative_l = true;
            }
            if ata_lowpass_r > 0.0 {
                if self.was_negative_r {
                    self.sub_octave_r = !self.sub_octave_r;
                }
                self.was_negative_r = false;
            } else {
                self.was_negative_r = true;
            }
            randy_l = f64::from(self.noise.left) / crate::noise::UINT_MAX * fuzz;
            invrandy_l = 1.0 - randy_l;
            randy_l /= 2.0;
            randy_r = f64::from(self.noise.right) / crate::noise::UINT_MAX * fuzz;
            invrandy_r = 1.0 - randy_r;
            randy_r /= 2.0;
            self.iir_sample_al = self.iir_sample_al * alt_bmount + ata_lowpass_l * iir_bmount;
            ata_lowpass_l -= self.iir_sample_al;
            self.iir_sample_bl = self.iir_sample_bl * alt_bmount + ata_lowpass_l * iir_bmount;
            ata_lowpass_l -= self.iir_sample_bl;
            self.iir_sample_cl = self.iir_sample_cl * alt_bmount + ata_lowpass_l * iir_bmount;
            ata_lowpass_l -= self.iir_sample_cl;
            self.iir_sample_dl = self.iir_sample_dl * alt_bmount + ata_lowpass_l * iir_bmount;
            ata_lowpass_l -= self.iir_sample_dl;
            self.iir_sample_el = self.iir_sample_el * alt_bmount + ata_lowpass_l * iir_bmount;
            ata_lowpass_l -= self.iir_sample_el;
            self.iir_sample_fl = self.iir_sample_fl * alt_bmount + ata_lowpass_l * iir_bmount;
            ata_lowpass_l -= self.iir_sample_fl;
            self.iir_sample_gl = self.iir_sample_gl * alt_bmount + ata_lowpass_l * iir_bmount;
            ata_lowpass_l -= self.iir_sample_gl;
            self.iir_sample_hl = self.iir_sample_hl * alt_bmount + ata_lowpass_l * iir_bmount;
            ata_lowpass_l -= self.iir_sample_hl;
            self.iir_sample_il = self.iir_sample_il * alt_bmount + ata_lowpass_l * iir_bmount;
            ata_lowpass_l -= self.iir_sample_il;
            self.iir_sample_jl = self.iir_sample_jl * alt_bmount + ata_lowpass_l * iir_bmount;
            ata_lowpass_l -= self.iir_sample_jl;
            self.iir_sample_kl = self.iir_sample_kl * alt_bmount + ata_lowpass_l * iir_bmount;
            ata_lowpass_l -= self.iir_sample_kl;
            self.iir_sample_ll = self.iir_sample_ll * alt_bmount + ata_lowpass_l * iir_bmount;
            ata_lowpass_l -= self.iir_sample_ll;
            self.iir_sample_ml = self.iir_sample_ml * alt_bmount + ata_lowpass_l * iir_bmount;
            ata_lowpass_l -= self.iir_sample_ml;
            self.iir_sample_nl = self.iir_sample_nl * alt_bmount + ata_lowpass_l * iir_bmount;
            ata_lowpass_l -= self.iir_sample_nl;
            self.iir_sample_ol = self.iir_sample_ol * alt_bmount + ata_lowpass_l * iir_bmount;
            ata_lowpass_l -= self.iir_sample_ol;
            self.iir_sample_pl = self.iir_sample_pl * alt_bmount + ata_lowpass_l * iir_bmount;
            ata_lowpass_l -= self.iir_sample_pl;
            self.iir_sample_ql = self.iir_sample_ql * alt_bmount + ata_lowpass_l * iir_bmount;
            ata_lowpass_l -= self.iir_sample_ql;
            self.iir_sample_rl = self.iir_sample_rl * alt_bmount + ata_lowpass_l * iir_bmount;
            ata_lowpass_l -= self.iir_sample_rl;
            self.iir_sample_sl = self.iir_sample_sl * alt_bmount + ata_lowpass_l * iir_bmount;
            ata_lowpass_l -= self.iir_sample_sl;
            self.iir_sample_tl = self.iir_sample_tl * alt_bmount + ata_lowpass_l * iir_bmount;
            ata_lowpass_l -= self.iir_sample_tl;
            self.iir_sample_ul = self.iir_sample_ul * alt_bmount + ata_lowpass_l * iir_bmount;
            ata_lowpass_l -= self.iir_sample_ul;
            self.iir_sample_vl = self.iir_sample_vl * alt_bmount + ata_lowpass_l * iir_bmount;
            ata_lowpass_l -= self.iir_sample_vl;
            self.iir_sample_ar = self.iir_sample_ar * alt_bmount + ata_lowpass_r * iir_bmount;
            ata_lowpass_r -= self.iir_sample_ar;
            self.iir_sample_br = self.iir_sample_br * alt_bmount + ata_lowpass_r * iir_bmount;
            ata_lowpass_r -= self.iir_sample_br;
            self.iir_sample_cr = self.iir_sample_cr * alt_bmount + ata_lowpass_r * iir_bmount;
            ata_lowpass_r -= self.iir_sample_cr;
            self.iir_sample_dr = self.iir_sample_dr * alt_bmount + ata_lowpass_r * iir_bmount;
            ata_lowpass_r -= self.iir_sample_dr;
            self.iir_sample_er = self.iir_sample_er * alt_bmount + ata_lowpass_r * iir_bmount;
            ata_lowpass_r -= self.iir_sample_er;
            self.iir_sample_fr = self.iir_sample_fr * alt_bmount + ata_lowpass_r * iir_bmount;
            ata_lowpass_r -= self.iir_sample_fr;
            self.iir_sample_gr = self.iir_sample_gr * alt_bmount + ata_lowpass_r * iir_bmount;
            ata_lowpass_r -= self.iir_sample_gr;
            self.iir_sample_hr = self.iir_sample_hr * alt_bmount + ata_lowpass_r * iir_bmount;
            ata_lowpass_r -= self.iir_sample_hr;
            self.iir_sample_ir = self.iir_sample_ir * alt_bmount + ata_lowpass_r * iir_bmount;
            ata_lowpass_r -= self.iir_sample_ir;
            self.iir_sample_jr = self.iir_sample_jr * alt_bmount + ata_lowpass_r * iir_bmount;
            ata_lowpass_r -= self.iir_sample_jr;
            self.iir_sample_kr = self.iir_sample_kr * alt_bmount + ata_lowpass_r * iir_bmount;
            ata_lowpass_r -= self.iir_sample_kr;
            self.iir_sample_lr = self.iir_sample_lr * alt_bmount + ata_lowpass_r * iir_bmount;
            ata_lowpass_r -= self.iir_sample_lr;
            self.iir_sample_mr = self.iir_sample_mr * alt_bmount + ata_lowpass_r * iir_bmount;
            ata_lowpass_r -= self.iir_sample_mr;
            self.iir_sample_nr = self.iir_sample_nr * alt_bmount + ata_lowpass_r * iir_bmount;
            ata_lowpass_r -= self.iir_sample_nr;
            self.iir_sample_or = self.iir_sample_or * alt_bmount + ata_lowpass_r * iir_bmount;
            ata_lowpass_r -= self.iir_sample_or;
            self.iir_sample_pr = self.iir_sample_pr * alt_bmount + ata_lowpass_r * iir_bmount;
            ata_lowpass_r -= self.iir_sample_pr;
            self.iir_sample_qr = self.iir_sample_qr * alt_bmount + ata_lowpass_r * iir_bmount;
            ata_lowpass_r -= self.iir_sample_qr;
            self.iir_sample_rr = self.iir_sample_rr * alt_bmount + ata_lowpass_r * iir_bmount;
            ata_lowpass_r -= self.iir_sample_rr;
            self.iir_sample_sr = self.iir_sample_sr * alt_bmount + ata_lowpass_r * iir_bmount;
            ata_lowpass_r -= self.iir_sample_sr;
            self.iir_sample_tr = self.iir_sample_tr * alt_bmount + ata_lowpass_r * iir_bmount;
            ata_lowpass_r -= self.iir_sample_tr;
            self.iir_sample_ur = self.iir_sample_ur * alt_bmount + ata_lowpass_r * iir_bmount;
            ata_lowpass_r -= self.iir_sample_ur;
            self.iir_sample_vr = self.iir_sample_vr * alt_bmount + ata_lowpass_r * iir_bmount;
            ata_lowpass_r -= self.iir_sample_vr;
            match self.bflip {
                1 => {
                    self.iir_head_bump_al += ata_lowpass_l * bass_gain;
                    crate::math::cubic_feedback(&mut self.iir_head_bump_al, head_bump_freq);
                    self.iir_head_bump_al = invrandy_l * self.iir_head_bump_al
                        + randy_l * self.iir_head_bump_bl
                        + randy_l * self.iir_head_bump_cl;
                    if self.iir_head_bump_al > 0.0 {
                        self.iir_head_bump_al -= clamp_l;
                    }
                    if self.iir_head_bump_al < 0.0 {
                        self.iir_head_bump_al += clamp_l;
                    }
                    head_bump_l = self.iir_head_bump_al;
                    self.iir_head_bump_ar += ata_lowpass_r * bass_gain;
                    crate::math::cubic_feedback(&mut self.iir_head_bump_ar, head_bump_freq);
                    self.iir_head_bump_ar = invrandy_r * self.iir_head_bump_ar
                        + randy_r * self.iir_head_bump_br
                        + randy_r * self.iir_head_bump_cr;
                    if self.iir_head_bump_ar > 0.0 {
                        self.iir_head_bump_ar -= clamp_r;
                    }
                    if self.iir_head_bump_ar < 0.0 {
                        self.iir_head_bump_ar += clamp_r;
                    }
                    head_bump_r = self.iir_head_bump_ar;
                }
                2 => {
                    self.iir_head_bump_bl += ata_lowpass_l * bass_gain;
                    crate::math::cubic_feedback(&mut self.iir_head_bump_bl, head_bump_freq);
                    self.iir_head_bump_bl = randy_l * self.iir_head_bump_al
                        + invrandy_l * self.iir_head_bump_bl
                        + randy_l * self.iir_head_bump_cl;
                    if self.iir_head_bump_bl > 0.0 {
                        self.iir_head_bump_bl -= clamp_l;
                    }
                    if self.iir_head_bump_bl < 0.0 {
                        self.iir_head_bump_bl += clamp_l;
                    }
                    head_bump_l = self.iir_head_bump_bl;
                    self.iir_head_bump_br += ata_lowpass_r * bass_gain;
                    crate::math::cubic_feedback(&mut self.iir_head_bump_br, head_bump_freq);
                    self.iir_head_bump_br = randy_r * self.iir_head_bump_ar
                        + invrandy_r * self.iir_head_bump_br
                        + randy_r * self.iir_head_bump_cr;
                    if self.iir_head_bump_br > 0.0 {
                        self.iir_head_bump_br -= clamp_r;
                    }
                    if self.iir_head_bump_br < 0.0 {
                        self.iir_head_bump_br += clamp_r;
                    }
                    head_bump_r = self.iir_head_bump_br;
                }
                3 => {
                    self.iir_head_bump_cl += ata_lowpass_l * bass_gain;
                    crate::math::cubic_feedback(&mut self.iir_head_bump_cl, head_bump_freq);
                    self.iir_head_bump_cl = randy_l * self.iir_head_bump_al
                        + randy_l * self.iir_head_bump_bl
                        + invrandy_l * self.iir_head_bump_cl;
                    if self.iir_head_bump_cl > 0.0 {
                        self.iir_head_bump_cl -= clamp_l;
                    }
                    if self.iir_head_bump_cl < 0.0 {
                        self.iir_head_bump_cl += clamp_l;
                    }
                    head_bump_l = self.iir_head_bump_cl;
                    self.iir_head_bump_cr += ata_lowpass_r * bass_gain;
                    crate::math::cubic_feedback(&mut self.iir_head_bump_cr, head_bump_freq);
                    self.iir_head_bump_cr = randy_r * self.iir_head_bump_ar
                        + randy_r * self.iir_head_bump_br
                        + invrandy_r * self.iir_head_bump_cr;
                    if self.iir_head_bump_cr > 0.0 {
                        self.iir_head_bump_cr -= clamp_r;
                    }
                    if self.iir_head_bump_cr < 0.0 {
                        self.iir_head_bump_cr += clamp_r;
                    }
                    head_bump_r = self.iir_head_bump_cr;
                }
                _ => {}
            }
            self.iir_sample_wl = self.iir_sample_wl * alt_bmount + head_bump_l * iir_bmount;
            head_bump_l -= self.iir_sample_wl;
            self.iir_sample_xl = self.iir_sample_xl * alt_bmount + head_bump_l * iir_bmount;
            head_bump_l -= self.iir_sample_xl;
            self.iir_sample_wr = self.iir_sample_wr * alt_bmount + head_bump_r * iir_bmount;
            head_bump_r -= self.iir_sample_wr;
            self.iir_sample_xr = self.iir_sample_xr * alt_bmount + head_bump_r * iir_bmount;
            head_bump_r -= self.iir_sample_xr;
            sub_bump_l = head_bump_l;
            self.iir_sample_yl = self.iir_sample_yl * alt_cmount + sub_bump_l * iir_cmount;
            sub_bump_l -= self.iir_sample_yl;
            sub_bump_r = head_bump_r;
            self.iir_sample_yr = self.iir_sample_yr * alt_cmount + sub_bump_r * iir_cmount;
            sub_bump_r -= self.iir_sample_yr;
            sub_bump_l = f64::abs(sub_bump_l);
            if !self.sub_octave_l {
                sub_bump_l = -sub_bump_l;
            }
            sub_bump_r = f64::abs(sub_bump_r);
            if !self.sub_octave_r {
                sub_bump_r = -sub_bump_r;
            }
            match self.bflip {
                1 => {
                    self.iir_sub_bump_al += sub_bump_l * sub_gain;
                    crate::math::cubic_feedback(&mut self.iir_sub_bump_al, sub_bump_freq);
                    self.iir_sub_bump_al = invrandy_l * self.iir_sub_bump_al
                        + randy_l * self.iir_sub_bump_bl
                        + randy_l * self.iir_sub_bump_cl;
                    if self.iir_sub_bump_al > 0.0 {
                        self.iir_sub_bump_al -= clamp_l;
                    }
                    if self.iir_sub_bump_al < 0.0 {
                        self.iir_sub_bump_al += clamp_l;
                    }
                    sub_bump_l = self.iir_sub_bump_al;
                    self.iir_sub_bump_ar += sub_bump_r * sub_gain;
                    crate::math::cubic_feedback(&mut self.iir_sub_bump_ar, sub_bump_freq);
                    self.iir_sub_bump_ar = invrandy_r * self.iir_sub_bump_ar
                        + randy_r * self.iir_sub_bump_br
                        + randy_r * self.iir_sub_bump_cr;
                    if self.iir_sub_bump_ar > 0.0 {
                        self.iir_sub_bump_ar -= clamp_r;
                    }
                    if self.iir_sub_bump_ar < 0.0 {
                        self.iir_sub_bump_ar += clamp_r;
                    }
                    sub_bump_r = self.iir_sub_bump_ar;
                }
                2 => {
                    self.iir_sub_bump_bl += sub_bump_l * sub_gain;
                    crate::math::cubic_feedback(&mut self.iir_sub_bump_bl, sub_bump_freq);
                    self.iir_sub_bump_bl = randy_l * self.iir_sub_bump_al
                        + invrandy_l * self.iir_sub_bump_bl
                        + randy_l * self.iir_sub_bump_cl;
                    if self.iir_sub_bump_bl > 0.0 {
                        self.iir_sub_bump_bl -= clamp_l;
                    }
                    if self.iir_sub_bump_bl < 0.0 {
                        self.iir_sub_bump_bl += clamp_l;
                    }
                    sub_bump_l = self.iir_sub_bump_bl;
                    self.iir_sub_bump_br += sub_bump_r * sub_gain;
                    crate::math::cubic_feedback(&mut self.iir_sub_bump_br, sub_bump_freq);
                    self.iir_sub_bump_br = randy_r * self.iir_sub_bump_ar
                        + invrandy_r * self.iir_sub_bump_br
                        + randy_r * self.iir_sub_bump_cr;
                    if self.iir_sub_bump_br > 0.0 {
                        self.iir_sub_bump_br -= clamp_r;
                    }
                    if self.iir_sub_bump_br < 0.0 {
                        self.iir_sub_bump_br += clamp_r;
                    }
                    sub_bump_r = self.iir_sub_bump_br;
                }
                3 => {
                    self.iir_sub_bump_cl += sub_bump_l * sub_gain;
                    crate::math::cubic_feedback(&mut self.iir_sub_bump_cl, sub_bump_freq);
                    self.iir_sub_bump_cl = randy_l * self.iir_sub_bump_al
                        + randy_l * self.iir_sub_bump_bl
                        + invrandy_l * self.iir_sub_bump_cl;
                    if self.iir_sub_bump_cl > 0.0 {
                        self.iir_sub_bump_cl -= clamp_l;
                    }
                    if self.iir_sub_bump_cl < 0.0 {
                        self.iir_sub_bump_cl += clamp_l;
                    }
                    sub_bump_l = self.iir_sub_bump_cl;
                    self.iir_sub_bump_cr += sub_bump_r * sub_gain;
                    crate::math::cubic_feedback(&mut self.iir_sub_bump_cr, sub_bump_freq);
                    self.iir_sub_bump_cr = randy_r * self.iir_sub_bump_ar
                        + randy_r * self.iir_sub_bump_br
                        + invrandy_r * self.iir_sub_bump_cr;
                    if self.iir_sub_bump_cr > 0.0 {
                        self.iir_sub_bump_cr -= clamp_r;
                    }
                    if self.iir_sub_bump_cr < 0.0 {
                        self.iir_sub_bump_cr += clamp_r;
                    }
                    sub_bump_r = self.iir_sub_bump_cr;
                }
                _ => {}
            }
            self.iir_sample_zl = self.iir_sample_zl * alt_cmount + sub_bump_l * iir_cmount;
            sub_bump_l -= self.iir_sample_zl;
            self.iir_sample_zr = self.iir_sample_zr * alt_cmount + sub_bump_r * iir_cmount;
            sub_bump_r -= self.iir_sample_zr;
            input_sample_l *= driveoutput;
            input_sample_r *= driveoutput;
            input_sample_l += (head_bump_l + self.last_head_bump_l) * bass_out_gain;
            input_sample_l += (sub_bump_l + self.last_sub_bump_l) * sub_out_gain;
            input_sample_r += (head_bump_r + self.last_head_bump_r) * bass_out_gain;
            input_sample_r += (sub_bump_r + self.last_sub_bump_r) * sub_out_gain;
            self.last_head_bump_l = head_bump_l;
            self.last_sub_bump_l = sub_bump_l;
            self.last_head_bump_r = head_bump_r;
            self.last_sub_bump_r = sub_bump_r;
            if wet != 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            self.flip = !self.flip;
            self.bflip += 1;
            if self.bflip < 1 || self.bflip > 3 {
                self.bflip = 1;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
