//! FromTape · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "FromTape",
    "rsfrts",
    &[
        Parameter::new("Louder", 0.5).linear(0.0, 2.0),
        Parameter::new("Softer", 0.5),
        Parameter::new("Weight", 0.5),
        Parameter::new("Output", 0.5).linear(0.0, 2.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    flip: i32,
    iir_mid_roller_al: f64,
    iir_mid_roller_bl: f64,
    iir_mid_roller_cl: f64,
    iir_mid_roller_ar: f64,
    iir_mid_roller_br: f64,
    iir_mid_roller_cr: f64,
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
    noise: crate::noise::Stereo,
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
        let &[control_louder, control_softer, control_weight, control_output, control_dry_wet] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let inputgain = f64::from(control_louder) * 2.0;
        let soften_control = f64::from(control_softer);
        let roll_amount: f64 = (1.0 - soften_control) / overallscale;
        let iir_amount: f64 = 0.004 * (1.0 - f64::from(control_weight)) / overallscale;
        let alt_amount: f64 = 1.0 - iir_amount;
        let outputgain = f64::from(control_output) * 2.0;
        let wet = f64::from(control_dry_wet);
        let mut highs_sample_l: f64 = 0.0;
        let mut subtract_l: f64;
        let mut bridgerectifier_l: f64;
        let mut temp_sample_l: f64;
        let mut dry_sample_l: f64;
        let mut highs_sample_r: f64 = 0.0;
        let mut subtract_r: f64;
        let mut bridgerectifier_r: f64;
        let mut temp_sample_r: f64;
        let mut dry_sample_r: f64;
        let mut randy: f64;
        let mut invrandy: f64;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            dry_sample_l = input_sample_l;
            dry_sample_r = input_sample_r;
            if inputgain != 1.0 {
                input_sample_l *= inputgain;
                input_sample_r *= inputgain;
            }
            randy = f64::from(self.noise.left) / crate::noise::UINT_MAX * soften_control;
            invrandy = 1.0 - randy;
            randy /= 2.0;
            subtract_l = 0.0;
            subtract_r = 0.0;
            temp_sample_l = input_sample_l;
            temp_sample_r = input_sample_r;
            self.iir_sample_al = self.iir_sample_al * alt_amount + temp_sample_l * iir_amount;
            temp_sample_l -= self.iir_sample_al;
            subtract_l += self.iir_sample_al;
            self.iir_sample_bl = self.iir_sample_bl * alt_amount + temp_sample_l * iir_amount;
            temp_sample_l -= self.iir_sample_bl;
            subtract_l += self.iir_sample_bl;
            self.iir_sample_cl = self.iir_sample_cl * alt_amount + temp_sample_l * iir_amount;
            temp_sample_l -= self.iir_sample_cl;
            subtract_l += self.iir_sample_cl;
            self.iir_sample_dl = self.iir_sample_dl * alt_amount + temp_sample_l * iir_amount;
            temp_sample_l -= self.iir_sample_dl;
            subtract_l += self.iir_sample_dl;
            self.iir_sample_el = self.iir_sample_el * alt_amount + temp_sample_l * iir_amount;
            temp_sample_l -= self.iir_sample_el;
            subtract_l += self.iir_sample_el;
            self.iir_sample_fl = self.iir_sample_fl * alt_amount + temp_sample_l * iir_amount;
            temp_sample_l -= self.iir_sample_fl;
            subtract_l += self.iir_sample_fl;
            self.iir_sample_gl = self.iir_sample_gl * alt_amount + temp_sample_l * iir_amount;
            temp_sample_l -= self.iir_sample_gl;
            subtract_l += self.iir_sample_gl;
            self.iir_sample_hl = self.iir_sample_hl * alt_amount + temp_sample_l * iir_amount;
            temp_sample_l -= self.iir_sample_hl;
            subtract_l += self.iir_sample_hl;
            self.iir_sample_il = self.iir_sample_il * alt_amount + temp_sample_l * iir_amount;
            temp_sample_l -= self.iir_sample_il;
            subtract_l += self.iir_sample_il;
            self.iir_sample_jl = self.iir_sample_jl * alt_amount + temp_sample_l * iir_amount;
            temp_sample_l -= self.iir_sample_jl;
            subtract_l += self.iir_sample_jl;
            self.iir_sample_kl = self.iir_sample_kl * alt_amount + temp_sample_l * iir_amount;
            temp_sample_l -= self.iir_sample_kl;
            subtract_l += self.iir_sample_kl;
            self.iir_sample_ll = self.iir_sample_ll * alt_amount + temp_sample_l * iir_amount;
            temp_sample_l -= self.iir_sample_ll;
            subtract_l += self.iir_sample_ll;
            self.iir_sample_ml = self.iir_sample_ml * alt_amount + temp_sample_l * iir_amount;
            temp_sample_l -= self.iir_sample_ml;
            subtract_l += self.iir_sample_ml;
            self.iir_sample_nl = self.iir_sample_nl * alt_amount + temp_sample_l * iir_amount;
            temp_sample_l -= self.iir_sample_nl;
            subtract_l += self.iir_sample_nl;
            self.iir_sample_ol = self.iir_sample_ol * alt_amount + temp_sample_l * iir_amount;
            temp_sample_l -= self.iir_sample_ol;
            subtract_l += self.iir_sample_ol;
            self.iir_sample_pl = self.iir_sample_pl * alt_amount + temp_sample_l * iir_amount;
            temp_sample_l -= self.iir_sample_pl;
            subtract_l += self.iir_sample_pl;
            self.iir_sample_ql = self.iir_sample_ql * alt_amount + temp_sample_l * iir_amount;
            temp_sample_l -= self.iir_sample_ql;
            subtract_l += self.iir_sample_ql;
            self.iir_sample_rl = self.iir_sample_rl * alt_amount + temp_sample_l * iir_amount;
            temp_sample_l -= self.iir_sample_rl;
            subtract_l += self.iir_sample_rl;
            self.iir_sample_sl = self.iir_sample_sl * alt_amount + temp_sample_l * iir_amount;
            temp_sample_l -= self.iir_sample_sl;
            subtract_l += self.iir_sample_sl;
            self.iir_sample_tl = self.iir_sample_tl * alt_amount + temp_sample_l * iir_amount;
            temp_sample_l -= self.iir_sample_tl;
            subtract_l += self.iir_sample_tl;
            self.iir_sample_ul = self.iir_sample_ul * alt_amount + temp_sample_l * iir_amount;
            temp_sample_l -= self.iir_sample_ul;
            subtract_l += self.iir_sample_ul;
            self.iir_sample_vl = self.iir_sample_vl * alt_amount + temp_sample_l * iir_amount;
            temp_sample_l -= self.iir_sample_vl;
            subtract_l += self.iir_sample_vl;
            self.iir_sample_wl = self.iir_sample_wl * alt_amount + temp_sample_l * iir_amount;
            temp_sample_l -= self.iir_sample_wl;
            subtract_l += self.iir_sample_wl;
            self.iir_sample_xl = self.iir_sample_xl * alt_amount + temp_sample_l * iir_amount;
            temp_sample_l -= self.iir_sample_xl;
            subtract_l += self.iir_sample_xl;
            self.iir_sample_yl = self.iir_sample_yl * alt_amount + temp_sample_l * iir_amount;
            temp_sample_l -= self.iir_sample_yl;
            subtract_l += self.iir_sample_yl;
            self.iir_sample_zl = self.iir_sample_zl * alt_amount + temp_sample_l * iir_amount;

            subtract_l += self.iir_sample_zl;
            self.iir_sample_ar = self.iir_sample_ar * alt_amount + temp_sample_r * iir_amount;
            temp_sample_r -= self.iir_sample_ar;
            subtract_r += self.iir_sample_ar;
            self.iir_sample_br = self.iir_sample_br * alt_amount + temp_sample_r * iir_amount;
            temp_sample_r -= self.iir_sample_br;
            subtract_r += self.iir_sample_br;
            self.iir_sample_cr = self.iir_sample_cr * alt_amount + temp_sample_r * iir_amount;
            temp_sample_r -= self.iir_sample_cr;
            subtract_r += self.iir_sample_cr;
            self.iir_sample_dr = self.iir_sample_dr * alt_amount + temp_sample_r * iir_amount;
            temp_sample_r -= self.iir_sample_dr;
            subtract_r += self.iir_sample_dr;
            self.iir_sample_er = self.iir_sample_er * alt_amount + temp_sample_r * iir_amount;
            temp_sample_r -= self.iir_sample_er;
            subtract_r += self.iir_sample_er;
            self.iir_sample_fr = self.iir_sample_fr * alt_amount + temp_sample_r * iir_amount;
            temp_sample_r -= self.iir_sample_fr;
            subtract_r += self.iir_sample_fr;
            self.iir_sample_gr = self.iir_sample_gr * alt_amount + temp_sample_r * iir_amount;
            temp_sample_r -= self.iir_sample_gr;
            subtract_r += self.iir_sample_gr;
            self.iir_sample_hr = self.iir_sample_hr * alt_amount + temp_sample_r * iir_amount;
            temp_sample_r -= self.iir_sample_hr;
            subtract_r += self.iir_sample_hr;
            self.iir_sample_ir = self.iir_sample_ir * alt_amount + temp_sample_r * iir_amount;
            temp_sample_r -= self.iir_sample_ir;
            subtract_r += self.iir_sample_ir;
            self.iir_sample_jr = self.iir_sample_jr * alt_amount + temp_sample_r * iir_amount;
            temp_sample_r -= self.iir_sample_jr;
            subtract_r += self.iir_sample_jr;
            self.iir_sample_kr = self.iir_sample_kr * alt_amount + temp_sample_r * iir_amount;
            temp_sample_r -= self.iir_sample_kr;
            subtract_r += self.iir_sample_kr;
            self.iir_sample_lr = self.iir_sample_lr * alt_amount + temp_sample_r * iir_amount;
            temp_sample_r -= self.iir_sample_lr;
            subtract_r += self.iir_sample_lr;
            self.iir_sample_mr = self.iir_sample_mr * alt_amount + temp_sample_r * iir_amount;
            temp_sample_r -= self.iir_sample_mr;
            subtract_r += self.iir_sample_mr;
            self.iir_sample_nr = self.iir_sample_nr * alt_amount + temp_sample_r * iir_amount;
            temp_sample_r -= self.iir_sample_nr;
            subtract_r += self.iir_sample_nr;
            self.iir_sample_or = self.iir_sample_or * alt_amount + temp_sample_r * iir_amount;
            temp_sample_r -= self.iir_sample_or;
            subtract_r += self.iir_sample_or;
            self.iir_sample_pr = self.iir_sample_pr * alt_amount + temp_sample_r * iir_amount;
            temp_sample_r -= self.iir_sample_pr;
            subtract_r += self.iir_sample_pr;
            self.iir_sample_qr = self.iir_sample_qr * alt_amount + temp_sample_r * iir_amount;
            temp_sample_r -= self.iir_sample_qr;
            subtract_r += self.iir_sample_qr;
            self.iir_sample_rr = self.iir_sample_rr * alt_amount + temp_sample_r * iir_amount;
            temp_sample_r -= self.iir_sample_rr;
            subtract_r += self.iir_sample_rr;
            self.iir_sample_sr = self.iir_sample_sr * alt_amount + temp_sample_r * iir_amount;
            temp_sample_r -= self.iir_sample_sr;
            subtract_r += self.iir_sample_sr;
            self.iir_sample_tr = self.iir_sample_tr * alt_amount + temp_sample_r * iir_amount;
            temp_sample_r -= self.iir_sample_tr;
            subtract_r += self.iir_sample_tr;
            self.iir_sample_ur = self.iir_sample_ur * alt_amount + temp_sample_r * iir_amount;
            temp_sample_r -= self.iir_sample_ur;
            subtract_r += self.iir_sample_ur;
            self.iir_sample_vr = self.iir_sample_vr * alt_amount + temp_sample_r * iir_amount;
            temp_sample_r -= self.iir_sample_vr;
            subtract_r += self.iir_sample_vr;
            self.iir_sample_wr = self.iir_sample_wr * alt_amount + temp_sample_r * iir_amount;
            temp_sample_r -= self.iir_sample_wr;
            subtract_r += self.iir_sample_wr;
            self.iir_sample_xr = self.iir_sample_xr * alt_amount + temp_sample_r * iir_amount;
            temp_sample_r -= self.iir_sample_xr;
            subtract_r += self.iir_sample_xr;
            self.iir_sample_yr = self.iir_sample_yr * alt_amount + temp_sample_r * iir_amount;
            temp_sample_r -= self.iir_sample_yr;
            subtract_r += self.iir_sample_yr;
            self.iir_sample_zr = self.iir_sample_zr * alt_amount + temp_sample_r * iir_amount;

            subtract_r += self.iir_sample_zr;
            input_sample_l -= subtract_l;
            input_sample_r -= subtract_r;
            if self.flip < 1 || self.flip > 3 {
                self.flip = 1;
            }
            match self.flip {
                1 => {
                    self.iir_mid_roller_al =
                        self.iir_mid_roller_al * (1.0 - roll_amount) + input_sample_l * roll_amount;
                    self.iir_mid_roller_al = invrandy * self.iir_mid_roller_al
                        + randy * self.iir_mid_roller_bl
                        + randy * self.iir_mid_roller_cl;
                    highs_sample_l = input_sample_l - self.iir_mid_roller_al;
                    self.iir_mid_roller_ar =
                        self.iir_mid_roller_ar * (1.0 - roll_amount) + input_sample_r * roll_amount;
                    self.iir_mid_roller_ar = invrandy * self.iir_mid_roller_ar
                        + randy * self.iir_mid_roller_br
                        + randy * self.iir_mid_roller_cr;
                    highs_sample_r = input_sample_r - self.iir_mid_roller_ar;
                }
                2 => {
                    self.iir_mid_roller_bl =
                        self.iir_mid_roller_bl * (1.0 - roll_amount) + input_sample_l * roll_amount;
                    self.iir_mid_roller_bl = randy * self.iir_mid_roller_al
                        + invrandy * self.iir_mid_roller_bl
                        + randy * self.iir_mid_roller_cl;
                    highs_sample_l = input_sample_l - self.iir_mid_roller_bl;
                    self.iir_mid_roller_br =
                        self.iir_mid_roller_br * (1.0 - roll_amount) + input_sample_r * roll_amount;
                    self.iir_mid_roller_br = randy * self.iir_mid_roller_ar
                        + invrandy * self.iir_mid_roller_br
                        + randy * self.iir_mid_roller_cr;
                    highs_sample_r = input_sample_r - self.iir_mid_roller_br;
                }
                3 => {
                    self.iir_mid_roller_cl =
                        self.iir_mid_roller_cl * (1.0 - roll_amount) + input_sample_l * roll_amount;
                    self.iir_mid_roller_cl = randy * self.iir_mid_roller_al
                        + randy * self.iir_mid_roller_bl
                        + invrandy * self.iir_mid_roller_cl;
                    highs_sample_l = input_sample_l - self.iir_mid_roller_cl;
                    self.iir_mid_roller_cr =
                        self.iir_mid_roller_cr * (1.0 - roll_amount) + input_sample_r * roll_amount;
                    self.iir_mid_roller_cr = randy * self.iir_mid_roller_ar
                        + randy * self.iir_mid_roller_br
                        + invrandy * self.iir_mid_roller_cr;
                    highs_sample_r = input_sample_r - self.iir_mid_roller_cr;
                }
                _ => {}
            }
            self.flip += 1;
            subtract_l = highs_sample_l;
            bridgerectifier_l = f64::abs(subtract_l) * 1.57079633;
            if bridgerectifier_l > 1.57079633 {
                bridgerectifier_l = 1.57079633;
            }
            bridgerectifier_l = 1.0 - f64::cos(bridgerectifier_l);
            if subtract_l > 0.0 {
                subtract_l = bridgerectifier_l;
            }
            if subtract_l < 0.0 {
                subtract_l = -bridgerectifier_l;
            }
            input_sample_l -= subtract_l;
            subtract_r = highs_sample_r;
            bridgerectifier_r = f64::abs(subtract_r) * 1.57079633;
            if bridgerectifier_r > 1.57079633 {
                bridgerectifier_r = 1.57079633;
            }
            bridgerectifier_r = 1.0 - f64::cos(bridgerectifier_r);
            if subtract_r > 0.0 {
                subtract_r = bridgerectifier_r;
            }
            if subtract_r < 0.0 {
                subtract_r = -bridgerectifier_r;
            }
            input_sample_r -= subtract_r;
            if outputgain != 1.0 {
                input_sample_l *= outputgain;
                input_sample_r *= outputgain;
            }
            if wet != 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
