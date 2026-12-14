//! SubsOnly · Airwindows (MIT)
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>("SubsOnly", "rssbon", &[]);

#[derive(Debug, Default)]
struct State {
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

impl Kernel<0> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let overallscale = crate::math::scale(sample_rate);
        let mut iir_amount: f64 = 2250.0 / 44100.0;
        let gaintarget: f64 = 1.42;
        let mut gain: f64;
        iir_amount /= overallscale;
        let alt_amount: f64 = 1.0 - iir_amount;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            gain = gaintarget;
            input_sample_l *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            self.iir_sample_al = self.iir_sample_al * alt_amount + input_sample_l * iir_amount;
            input_sample_l = self.iir_sample_al;
            input_sample_l *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            self.iir_sample_bl = self.iir_sample_bl * alt_amount + input_sample_l * iir_amount;
            input_sample_l = self.iir_sample_bl;
            input_sample_l *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            self.iir_sample_cl = self.iir_sample_cl * alt_amount + input_sample_l * iir_amount;
            input_sample_l = self.iir_sample_cl;
            input_sample_l *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            self.iir_sample_dl = self.iir_sample_dl * alt_amount + input_sample_l * iir_amount;
            input_sample_l = self.iir_sample_dl;
            input_sample_l *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            self.iir_sample_el = self.iir_sample_el * alt_amount + input_sample_l * iir_amount;
            input_sample_l = self.iir_sample_el;
            input_sample_l *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            self.iir_sample_fl = self.iir_sample_fl * alt_amount + input_sample_l * iir_amount;
            input_sample_l = self.iir_sample_fl;
            input_sample_l *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            self.iir_sample_gl = self.iir_sample_gl * alt_amount + input_sample_l * iir_amount;
            input_sample_l = self.iir_sample_gl;
            input_sample_l *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            self.iir_sample_hl = self.iir_sample_hl * alt_amount + input_sample_l * iir_amount;
            input_sample_l = self.iir_sample_hl;
            input_sample_l *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            self.iir_sample_il = self.iir_sample_il * alt_amount + input_sample_l * iir_amount;
            input_sample_l = self.iir_sample_il;
            input_sample_l *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            self.iir_sample_jl = self.iir_sample_jl * alt_amount + input_sample_l * iir_amount;
            input_sample_l = self.iir_sample_jl;
            input_sample_l *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            self.iir_sample_kl = self.iir_sample_kl * alt_amount + input_sample_l * iir_amount;
            input_sample_l = self.iir_sample_kl;
            input_sample_l *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            self.iir_sample_ll = self.iir_sample_ll * alt_amount + input_sample_l * iir_amount;
            input_sample_l = self.iir_sample_ll;
            input_sample_l *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            self.iir_sample_ml = self.iir_sample_ml * alt_amount + input_sample_l * iir_amount;
            input_sample_l = self.iir_sample_ml;
            input_sample_l *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            self.iir_sample_nl = self.iir_sample_nl * alt_amount + input_sample_l * iir_amount;
            input_sample_l = self.iir_sample_nl;
            input_sample_l *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            self.iir_sample_ol = self.iir_sample_ol * alt_amount + input_sample_l * iir_amount;
            input_sample_l = self.iir_sample_ol;
            input_sample_l *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            self.iir_sample_pl = self.iir_sample_pl * alt_amount + input_sample_l * iir_amount;
            input_sample_l = self.iir_sample_pl;
            input_sample_l *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            self.iir_sample_ql = self.iir_sample_ql * alt_amount + input_sample_l * iir_amount;
            input_sample_l = self.iir_sample_ql;
            input_sample_l *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            self.iir_sample_rl = self.iir_sample_rl * alt_amount + input_sample_l * iir_amount;
            input_sample_l = self.iir_sample_rl;
            input_sample_l *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            self.iir_sample_sl = self.iir_sample_sl * alt_amount + input_sample_l * iir_amount;
            input_sample_l = self.iir_sample_sl;
            input_sample_l *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            self.iir_sample_tl = self.iir_sample_tl * alt_amount + input_sample_l * iir_amount;
            input_sample_l = self.iir_sample_tl;
            input_sample_l *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            self.iir_sample_ul = self.iir_sample_ul * alt_amount + input_sample_l * iir_amount;
            input_sample_l = self.iir_sample_ul;
            input_sample_l *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            self.iir_sample_vl = self.iir_sample_vl * alt_amount + input_sample_l * iir_amount;
            input_sample_l = self.iir_sample_vl;
            input_sample_l *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            self.iir_sample_wl = self.iir_sample_wl * alt_amount + input_sample_l * iir_amount;
            input_sample_l = self.iir_sample_wl;
            input_sample_l *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            self.iir_sample_xl = self.iir_sample_xl * alt_amount + input_sample_l * iir_amount;
            input_sample_l = self.iir_sample_xl;
            input_sample_l *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            self.iir_sample_yl = self.iir_sample_yl * alt_amount + input_sample_l * iir_amount;
            input_sample_l = self.iir_sample_yl;
            input_sample_l *= gain;

            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            self.iir_sample_zl = self.iir_sample_zl * alt_amount + input_sample_l * iir_amount;
            input_sample_l = self.iir_sample_zl;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            gain = gaintarget;
            input_sample_r *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            self.iir_sample_ar = self.iir_sample_ar * alt_amount + input_sample_r * iir_amount;
            input_sample_r = self.iir_sample_ar;
            input_sample_r *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            self.iir_sample_br = self.iir_sample_br * alt_amount + input_sample_r * iir_amount;
            input_sample_r = self.iir_sample_br;
            input_sample_r *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            self.iir_sample_cr = self.iir_sample_cr * alt_amount + input_sample_r * iir_amount;
            input_sample_r = self.iir_sample_cr;
            input_sample_r *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            self.iir_sample_dr = self.iir_sample_dr * alt_amount + input_sample_r * iir_amount;
            input_sample_r = self.iir_sample_dr;
            input_sample_r *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            self.iir_sample_er = self.iir_sample_er * alt_amount + input_sample_r * iir_amount;
            input_sample_r = self.iir_sample_er;
            input_sample_r *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            self.iir_sample_fr = self.iir_sample_fr * alt_amount + input_sample_r * iir_amount;
            input_sample_r = self.iir_sample_fr;
            input_sample_r *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            self.iir_sample_gr = self.iir_sample_gr * alt_amount + input_sample_r * iir_amount;
            input_sample_r = self.iir_sample_gr;
            input_sample_r *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            self.iir_sample_hr = self.iir_sample_hr * alt_amount + input_sample_r * iir_amount;
            input_sample_r = self.iir_sample_hr;
            input_sample_r *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            self.iir_sample_ir = self.iir_sample_ir * alt_amount + input_sample_r * iir_amount;
            input_sample_r = self.iir_sample_ir;
            input_sample_r *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            self.iir_sample_jr = self.iir_sample_jr * alt_amount + input_sample_r * iir_amount;
            input_sample_r = self.iir_sample_jr;
            input_sample_r *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            self.iir_sample_kr = self.iir_sample_kr * alt_amount + input_sample_r * iir_amount;
            input_sample_r = self.iir_sample_kr;
            input_sample_r *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            self.iir_sample_lr = self.iir_sample_lr * alt_amount + input_sample_r * iir_amount;
            input_sample_r = self.iir_sample_lr;
            input_sample_r *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            self.iir_sample_mr = self.iir_sample_mr * alt_amount + input_sample_r * iir_amount;
            input_sample_r = self.iir_sample_mr;
            input_sample_r *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            self.iir_sample_nr = self.iir_sample_nr * alt_amount + input_sample_r * iir_amount;
            input_sample_r = self.iir_sample_nr;
            input_sample_r *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            self.iir_sample_or = self.iir_sample_or * alt_amount + input_sample_r * iir_amount;
            input_sample_r = self.iir_sample_or;
            input_sample_r *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            self.iir_sample_pr = self.iir_sample_pr * alt_amount + input_sample_r * iir_amount;
            input_sample_r = self.iir_sample_pr;
            input_sample_r *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            self.iir_sample_qr = self.iir_sample_qr * alt_amount + input_sample_r * iir_amount;
            input_sample_r = self.iir_sample_qr;
            input_sample_r *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            self.iir_sample_rr = self.iir_sample_rr * alt_amount + input_sample_r * iir_amount;
            input_sample_r = self.iir_sample_rr;
            input_sample_r *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            self.iir_sample_sr = self.iir_sample_sr * alt_amount + input_sample_r * iir_amount;
            input_sample_r = self.iir_sample_sr;
            input_sample_r *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            self.iir_sample_tr = self.iir_sample_tr * alt_amount + input_sample_r * iir_amount;
            input_sample_r = self.iir_sample_tr;
            input_sample_r *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            self.iir_sample_ur = self.iir_sample_ur * alt_amount + input_sample_r * iir_amount;
            input_sample_r = self.iir_sample_ur;
            input_sample_r *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            self.iir_sample_vr = self.iir_sample_vr * alt_amount + input_sample_r * iir_amount;
            input_sample_r = self.iir_sample_vr;
            input_sample_r *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            self.iir_sample_wr = self.iir_sample_wr * alt_amount + input_sample_r * iir_amount;
            input_sample_r = self.iir_sample_wr;
            input_sample_r *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            self.iir_sample_xr = self.iir_sample_xr * alt_amount + input_sample_r * iir_amount;
            input_sample_r = self.iir_sample_xr;
            input_sample_r *= gain;
            gain = (gain - 1.0) * 0.75 + 1.0;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            self.iir_sample_yr = self.iir_sample_yr * alt_amount + input_sample_r * iir_amount;
            input_sample_r = self.iir_sample_yr;
            input_sample_r *= gain;

            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            self.iir_sample_zr = self.iir_sample_zr * alt_amount + input_sample_r * iir_amount;
            input_sample_r = self.iir_sample_zr;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
