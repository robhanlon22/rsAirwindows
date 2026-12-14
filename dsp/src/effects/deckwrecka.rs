//! Deckwrecka · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Deckwrecka", "rsdkwr", &[Parameter::new("Wreck", 0.0)]);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    bflip: i32,
    iir_head_bump_al: f64,
    iir_head_bump_bl: f64,
    iir_head_bump_cl: f64,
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
    iir_head_bump_ar: f64,
    iir_head_bump_br: f64,
    iir_head_bump_cr: f64,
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
}

impl Default for State {
    fn default() -> Self {
        Self {
            noise: crate::noise::Stereo::default(),
            bflip: 1,
            iir_head_bump_al: 0.0,
            iir_head_bump_bl: 0.0,
            iir_head_bump_cl: 0.0,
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
            iir_head_bump_ar: 0.0,
            iir_head_bump_br: 0.0,
            iir_head_bump_cr: 0.0,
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
        }
    }
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_wreck] = params;
        let overallscale = crate::math::scale(sample_rate);
        let wreck = f64::powf(f64::from(control_wreck), 2.0);
        let mut randy_l: f64;
        let mut randy_r: f64;
        let mut head_bump_l: f64;
        let mut head_bump_r: f64;
        let head_bump_freq: f64 = 0.01 / overallscale;
        let iir_hp_amount: f64 = 1.4e-06 / overallscale;
        let alt_hp_amount: f64 = 1.0 - iir_hp_amount;
        let mut temp_sample: f64;
        let mut bridgerectifier: f64;
        let mut correction: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            self.bflip += 1;
            if self.bflip < 1 || self.bflip > 3 {
                self.bflip = 1;
            }
            randy_l = f64::from(self.noise.left) / crate::noise::UINT_MAX;
            crate::noise::xorshift(&mut self.noise.left);
            randy_l += f64::from(self.noise.left) / crate::noise::UINT_MAX;
            crate::noise::xorshift(&mut self.noise.left);
            randy_l += f64::from(self.noise.left) / crate::noise::UINT_MAX;
            crate::noise::xorshift(&mut self.noise.left);
            randy_l += f64::from(self.noise.left) / crate::noise::UINT_MAX;
            crate::noise::xorshift(&mut self.noise.left);
            randy_l += f64::from(self.noise.left) / crate::noise::UINT_MAX;
            crate::noise::xorshift(&mut self.noise.left);
            randy_l += f64::from(self.noise.left) / crate::noise::UINT_MAX;
            randy_l /= 6.0;
            randy_l *= wreck;
            randy_r = f64::from(self.noise.right) / crate::noise::UINT_MAX;
            crate::noise::xorshift(&mut self.noise.right);
            randy_r += f64::from(self.noise.right) / crate::noise::UINT_MAX;
            crate::noise::xorshift(&mut self.noise.right);
            randy_r += f64::from(self.noise.right) / crate::noise::UINT_MAX;
            crate::noise::xorshift(&mut self.noise.right);
            randy_r += f64::from(self.noise.right) / crate::noise::UINT_MAX;
            crate::noise::xorshift(&mut self.noise.right);
            randy_r += f64::from(self.noise.right) / crate::noise::UINT_MAX;
            crate::noise::xorshift(&mut self.noise.right);
            randy_r += f64::from(self.noise.right) / crate::noise::UINT_MAX;
            randy_r /= 6.0;
            randy_r *= wreck;
            match self.bflip {
                1 => {
                    self.iir_head_bump_al += input_sample_l * randy_l;
                    self.iir_head_bump_al -= self.iir_head_bump_al
                        * self.iir_head_bump_al
                        * self.iir_head_bump_al
                        * head_bump_freq;
                    self.iir_head_bump_ar += input_sample_r * randy_r;
                    self.iir_head_bump_ar -= self.iir_head_bump_ar
                        * self.iir_head_bump_ar
                        * self.iir_head_bump_ar
                        * head_bump_freq;
                }
                2 => {
                    self.iir_head_bump_bl += input_sample_l * randy_l;
                    self.iir_head_bump_bl -= self.iir_head_bump_bl
                        * self.iir_head_bump_bl
                        * self.iir_head_bump_bl
                        * head_bump_freq;
                    self.iir_head_bump_br += input_sample_r * randy_r;
                    self.iir_head_bump_br -= self.iir_head_bump_br
                        * self.iir_head_bump_br
                        * self.iir_head_bump_br
                        * head_bump_freq;
                }
                3 => {
                    self.iir_head_bump_cl += input_sample_l * randy_l;
                    self.iir_head_bump_cl -= self.iir_head_bump_cl
                        * self.iir_head_bump_cl
                        * self.iir_head_bump_cl
                        * head_bump_freq;
                    self.iir_head_bump_cr += input_sample_r * randy_r;
                    self.iir_head_bump_cr -= self.iir_head_bump_cr
                        * self.iir_head_bump_cr
                        * self.iir_head_bump_cr
                        * head_bump_freq;
                }
                _ => {}
            }
            head_bump_l = self.iir_head_bump_al + self.iir_head_bump_bl + self.iir_head_bump_cl;
            head_bump_r = self.iir_head_bump_ar + self.iir_head_bump_br + self.iir_head_bump_cr;
            temp_sample = head_bump_l;
            self.iir_sample_al = self.iir_sample_al * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_al;
            correction = self.iir_sample_al;
            self.iir_sample_bl = self.iir_sample_bl * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_bl;
            correction += self.iir_sample_bl;
            self.iir_sample_cl = self.iir_sample_cl * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_cl;
            correction += self.iir_sample_cl;
            self.iir_sample_dl = self.iir_sample_dl * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_dl;
            correction += self.iir_sample_dl;
            self.iir_sample_el = self.iir_sample_el * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_el;
            correction += self.iir_sample_el;
            self.iir_sample_fl = self.iir_sample_fl * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_fl;
            correction += self.iir_sample_fl;
            self.iir_sample_gl = self.iir_sample_gl * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_gl;
            correction += self.iir_sample_gl;
            self.iir_sample_hl = self.iir_sample_hl * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_hl;
            correction += self.iir_sample_hl;
            self.iir_sample_il = self.iir_sample_il * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_il;
            correction += self.iir_sample_il;
            self.iir_sample_jl = self.iir_sample_jl * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_jl;
            correction += self.iir_sample_jl;
            self.iir_sample_kl = self.iir_sample_kl * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_kl;
            correction += self.iir_sample_kl;
            self.iir_sample_ll = self.iir_sample_ll * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_ll;
            correction += self.iir_sample_ll;
            self.iir_sample_ml = self.iir_sample_ml * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_ml;
            correction += self.iir_sample_ml;
            self.iir_sample_nl = self.iir_sample_nl * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_nl;
            correction += self.iir_sample_nl;
            self.iir_sample_ol = self.iir_sample_ol * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_ol;
            correction += self.iir_sample_ol;
            self.iir_sample_pl = self.iir_sample_pl * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_pl;
            correction += self.iir_sample_pl;
            self.iir_sample_ql = self.iir_sample_ql * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_ql;
            correction += self.iir_sample_ql;
            self.iir_sample_rl = self.iir_sample_rl * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_rl;
            correction += self.iir_sample_rl;
            self.iir_sample_sl = self.iir_sample_sl * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_sl;
            correction += self.iir_sample_sl;
            self.iir_sample_tl = self.iir_sample_tl * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_tl;
            correction += self.iir_sample_tl;
            self.iir_sample_ul = self.iir_sample_ul * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_ul;
            correction += self.iir_sample_ul;
            self.iir_sample_vl = self.iir_sample_vl * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_vl;
            correction += self.iir_sample_vl;
            self.iir_sample_wl = self.iir_sample_wl * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_wl;
            correction += self.iir_sample_wl;
            self.iir_sample_xl = self.iir_sample_xl * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_xl;
            correction += self.iir_sample_xl;
            self.iir_sample_yl = self.iir_sample_yl * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_yl;
            correction += self.iir_sample_yl;
            self.iir_sample_zl = self.iir_sample_zl * alt_hp_amount + temp_sample * iir_hp_amount;

            correction += self.iir_sample_zl;
            head_bump_l -= correction;
            head_bump_l *= 1.0 - wreck / 2.0;
            temp_sample = head_bump_r;
            self.iir_sample_ar = self.iir_sample_ar * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_ar;
            correction = self.iir_sample_ar;
            self.iir_sample_br = self.iir_sample_br * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_br;
            correction += self.iir_sample_br;
            self.iir_sample_cr = self.iir_sample_cr * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_cr;
            correction += self.iir_sample_cr;
            self.iir_sample_dr = self.iir_sample_dr * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_dr;
            correction += self.iir_sample_dr;
            self.iir_sample_er = self.iir_sample_er * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_er;
            correction += self.iir_sample_er;
            self.iir_sample_fr = self.iir_sample_fr * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_fr;
            correction += self.iir_sample_fr;
            self.iir_sample_gr = self.iir_sample_gr * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_gr;
            correction += self.iir_sample_gr;
            self.iir_sample_hr = self.iir_sample_hr * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_hr;
            correction += self.iir_sample_hr;
            self.iir_sample_ir = self.iir_sample_ir * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_ir;
            correction += self.iir_sample_ir;
            self.iir_sample_jr = self.iir_sample_jr * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_jr;
            correction += self.iir_sample_jr;
            self.iir_sample_kr = self.iir_sample_kr * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_kr;
            correction += self.iir_sample_kr;
            self.iir_sample_lr = self.iir_sample_lr * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_lr;
            correction += self.iir_sample_lr;
            self.iir_sample_mr = self.iir_sample_mr * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_mr;
            correction += self.iir_sample_mr;
            self.iir_sample_nr = self.iir_sample_nr * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_nr;
            correction += self.iir_sample_nr;
            self.iir_sample_or = self.iir_sample_or * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_or;
            correction += self.iir_sample_or;
            self.iir_sample_pr = self.iir_sample_pr * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_pr;
            correction += self.iir_sample_pr;
            self.iir_sample_qr = self.iir_sample_qr * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_qr;
            correction += self.iir_sample_qr;
            self.iir_sample_rr = self.iir_sample_rr * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_rr;
            correction += self.iir_sample_rr;
            self.iir_sample_sr = self.iir_sample_sr * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_sr;
            correction += self.iir_sample_sr;
            self.iir_sample_tr = self.iir_sample_tr * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_tr;
            correction += self.iir_sample_tr;
            self.iir_sample_ur = self.iir_sample_ur * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_ur;
            correction += self.iir_sample_ur;
            self.iir_sample_vr = self.iir_sample_vr * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_vr;
            correction += self.iir_sample_vr;
            self.iir_sample_wr = self.iir_sample_wr * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_wr;
            correction += self.iir_sample_wr;
            self.iir_sample_xr = self.iir_sample_xr * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_xr;
            correction += self.iir_sample_xr;
            self.iir_sample_yr = self.iir_sample_yr * alt_hp_amount + temp_sample * iir_hp_amount;
            temp_sample -= self.iir_sample_yr;
            correction += self.iir_sample_yr;
            self.iir_sample_zr = self.iir_sample_zr * alt_hp_amount + temp_sample * iir_hp_amount;

            correction += self.iir_sample_zr;
            head_bump_r -= correction;
            head_bump_r *= 1.0 - wreck / 2.0;
            bridgerectifier = f64::abs(head_bump_l);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if head_bump_l > 0.0 {
                head_bump_l = bridgerectifier;
            } else {
                head_bump_l = -bridgerectifier;
            }
            bridgerectifier = f64::abs(head_bump_r);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if head_bump_r > 0.0 {
                head_bump_r = bridgerectifier;
            } else {
                head_bump_r = -bridgerectifier;
            }
            input_sample_l *= 1.0 - wreck;
            input_sample_l += head_bump_l * wreck;
            input_sample_r *= 1.0 - wreck;
            input_sample_r += head_bump_r * wreck;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
