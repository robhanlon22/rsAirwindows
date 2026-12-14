//! AtmosphereBuss · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("AtmosphereBuss", "rsatbs", &[Parameter::new("Input", 1.0)]);

#[derive(Debug)]
struct State {
    gainchase: f64,
    settingchase: f64,
    chasespeed: f64,
    noise: crate::noise::Stereo,
    last_sample_al: f64,
    last_sample_bl: f64,
    last_sample_cl: f64,
    last_sample_dl: f64,
    last_sample_el: f64,
    last_sample_fl: f64,
    last_sample_gl: f64,
    last_sample_hl: f64,
    last_sample_il: f64,
    last_sample_jl: f64,
    last_sample_kl: f64,
    last_sample_ll: f64,
    last_sample_ml: f64,
    last_sample_ar: f64,
    last_sample_br: f64,
    last_sample_cr: f64,
    last_sample_dr: f64,
    last_sample_er: f64,
    last_sample_fr: f64,
    last_sample_gr: f64,
    last_sample_hr: f64,
    last_sample_ir: f64,
    last_sample_jr: f64,
    last_sample_kr: f64,
    last_sample_lr: f64,
    last_sample_mr: f64,
    threshold_a: f64,
    threshold_b: f64,
    threshold_c: f64,
    threshold_d: f64,
    threshold_e: f64,
    threshold_f: f64,
    threshold_g: f64,
    threshold_h: f64,
    threshold_i: f64,
    threshold_j: f64,
    threshold_k: f64,
    threshold_l: f64,
    threshold_m: f64,
}

impl Default for State {
    fn default() -> Self {
        Self {
            gainchase: -90.0,
            settingchase: -90.0,
            chasespeed: 350.0,
            noise: crate::noise::Stereo::default(),
            last_sample_al: 0.0,
            last_sample_bl: 0.0,
            last_sample_cl: 0.0,
            last_sample_dl: 0.0,
            last_sample_el: 0.0,
            last_sample_fl: 0.0,
            last_sample_gl: 0.0,
            last_sample_hl: 0.0,
            last_sample_il: 0.0,
            last_sample_jl: 0.0,
            last_sample_kl: 0.0,
            last_sample_ll: 0.0,
            last_sample_ml: 0.0,
            last_sample_ar: 0.0,
            last_sample_br: 0.0,
            last_sample_cr: 0.0,
            last_sample_dr: 0.0,
            last_sample_er: 0.0,
            last_sample_fr: 0.0,
            last_sample_gr: 0.0,
            last_sample_hr: 0.0,
            last_sample_ir: 0.0,
            last_sample_jr: 0.0,
            last_sample_kr: 0.0,
            last_sample_lr: 0.0,
            last_sample_mr: 0.0,
            threshold_a: 0.618033988749894,
            threshold_b: 0.679837387624884,
            threshold_c: 0.747821126387373,
            threshold_d: 0.82260323902611,
            threshold_e: 0.904863562928721,
            threshold_f: 0.995349919221593,
            threshold_g: 1.094884911143752,
            threshold_h: 1.204373402258128,
            threshold_i: 1.32481074248394,
            threshold_j: 1.457291816732335,
            threshold_k: 1.603020998405568,
            threshold_l: 1.763323098246125,
            threshold_m: 1.939655408070737,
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
        let &[control_input] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut dry_sample_l: f64;
        let mut dry_sample_r: f64;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut clamp: f64;
        let inputgain = f64::from(control_input);
        if self.settingchase != inputgain {
            self.chasespeed *= 2.0;
            self.settingchase = inputgain;
        }
        if self.chasespeed > 2500.0 {
            self.chasespeed = 2500.0;
        }
        if self.gainchase < 0.0 {
            self.gainchase = inputgain;
        }
        self.threshold_a = 0.618033988749894 / overallscale;
        self.threshold_b = 0.679837387624884 / overallscale;
        self.threshold_c = 0.747821126387373 / overallscale;
        self.threshold_d = 0.82260323902611 / overallscale;
        self.threshold_e = 0.904863562928721 / overallscale;
        self.threshold_f = 0.995349919221593 / overallscale;
        self.threshold_g = 1.094884911143752 / overallscale;
        self.threshold_h = 1.204373402258128 / overallscale;
        self.threshold_i = 1.32481074248394 / overallscale;
        self.threshold_j = 1.457291816732335 / overallscale;
        self.threshold_k = 1.603020998405568 / overallscale;
        self.threshold_l = 1.763323098246125 / overallscale;
        self.threshold_m = 1.939655408070737 / overallscale;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            self.chasespeed *= 0.9999;
            self.chasespeed -= 0.01;
            if self.chasespeed < 350.0 {
                self.chasespeed = 350.0;
            }
            self.gainchase =
                (self.gainchase * self.chasespeed + inputgain) / (self.chasespeed + 1.0);
            if 1.0 != self.gainchase {
                input_sample_l *= self.gainchase;
                input_sample_r *= self.gainchase;
            }
            dry_sample_l = input_sample_l;
            dry_sample_r = input_sample_r;
            clamp = input_sample_l - self.last_sample_al;
            if clamp > self.threshold_a {
                input_sample_l = self.last_sample_al + self.threshold_a;
            }
            if -clamp > self.threshold_a {
                input_sample_l = self.last_sample_al - self.threshold_a;
            }
            clamp = input_sample_l - self.last_sample_bl;
            if clamp > self.threshold_b {
                input_sample_l = self.last_sample_bl + self.threshold_b;
            }
            if -clamp > self.threshold_b {
                input_sample_l = self.last_sample_bl - self.threshold_b;
            }
            clamp = input_sample_l - self.last_sample_cl;
            if clamp > self.threshold_c {
                input_sample_l = self.last_sample_cl + self.threshold_c;
            }
            if -clamp > self.threshold_c {
                input_sample_l = self.last_sample_cl - self.threshold_c;
            }
            clamp = input_sample_l - self.last_sample_dl;
            if clamp > self.threshold_d {
                input_sample_l = self.last_sample_dl + self.threshold_d;
            }
            if -clamp > self.threshold_d {
                input_sample_l = self.last_sample_dl - self.threshold_d;
            }
            clamp = input_sample_l - self.last_sample_el;
            if clamp > self.threshold_e {
                input_sample_l = self.last_sample_el + self.threshold_e;
            }
            if -clamp > self.threshold_e {
                input_sample_l = self.last_sample_el - self.threshold_e;
            }
            clamp = input_sample_l - self.last_sample_fl;
            if clamp > self.threshold_f {
                input_sample_l = self.last_sample_fl + self.threshold_f;
            }
            if -clamp > self.threshold_f {
                input_sample_l = self.last_sample_fl - self.threshold_f;
            }
            clamp = input_sample_l - self.last_sample_gl;
            if clamp > self.threshold_g {
                input_sample_l = self.last_sample_gl + self.threshold_g;
            }
            if -clamp > self.threshold_g {
                input_sample_l = self.last_sample_gl - self.threshold_g;
            }
            clamp = input_sample_l - self.last_sample_hl;
            if clamp > self.threshold_h {
                input_sample_l = self.last_sample_hl + self.threshold_h;
            }
            if -clamp > self.threshold_h {
                input_sample_l = self.last_sample_hl - self.threshold_h;
            }
            clamp = input_sample_l - self.last_sample_il;
            if clamp > self.threshold_i {
                input_sample_l = self.last_sample_il + self.threshold_i;
            }
            if -clamp > self.threshold_i {
                input_sample_l = self.last_sample_il - self.threshold_i;
            }
            clamp = input_sample_l - self.last_sample_jl;
            if clamp > self.threshold_j {
                input_sample_l = self.last_sample_jl + self.threshold_j;
            }
            if -clamp > self.threshold_j {
                input_sample_l = self.last_sample_jl - self.threshold_j;
            }
            clamp = input_sample_l - self.last_sample_kl;
            if clamp > self.threshold_k {
                input_sample_l = self.last_sample_kl + self.threshold_k;
            }
            if -clamp > self.threshold_k {
                input_sample_l = self.last_sample_kl - self.threshold_k;
            }
            clamp = input_sample_l - self.last_sample_ll;
            if clamp > self.threshold_l {
                input_sample_l = self.last_sample_ll + self.threshold_l;
            }
            if -clamp > self.threshold_l {
                input_sample_l = self.last_sample_ll - self.threshold_l;
            }
            clamp = input_sample_l - self.last_sample_ml;
            if clamp > self.threshold_m {
                input_sample_l = self.last_sample_ml + self.threshold_m;
            }
            if -clamp > self.threshold_m {
                input_sample_l = self.last_sample_ml - self.threshold_m;
            }
            self.last_sample_ml = self.last_sample_ll;
            self.last_sample_ll = self.last_sample_kl;
            self.last_sample_kl = self.last_sample_jl;
            self.last_sample_jl = self.last_sample_il;
            self.last_sample_il = self.last_sample_hl;
            self.last_sample_hl = self.last_sample_gl;
            self.last_sample_gl = self.last_sample_fl;
            self.last_sample_fl = self.last_sample_el;
            self.last_sample_el = self.last_sample_dl;
            self.last_sample_dl = self.last_sample_cl;
            self.last_sample_cl = self.last_sample_bl;
            self.last_sample_bl = self.last_sample_al;
            self.last_sample_al = dry_sample_l;
            clamp = input_sample_r - self.last_sample_ar;
            if clamp > self.threshold_a {
                input_sample_r = self.last_sample_ar + self.threshold_a;
            }
            if -clamp > self.threshold_a {
                input_sample_r = self.last_sample_ar - self.threshold_a;
            }
            clamp = input_sample_r - self.last_sample_br;
            if clamp > self.threshold_b {
                input_sample_r = self.last_sample_br + self.threshold_b;
            }
            if -clamp > self.threshold_b {
                input_sample_r = self.last_sample_br - self.threshold_b;
            }
            clamp = input_sample_r - self.last_sample_cr;
            if clamp > self.threshold_c {
                input_sample_r = self.last_sample_cr + self.threshold_c;
            }
            if -clamp > self.threshold_c {
                input_sample_r = self.last_sample_cr - self.threshold_c;
            }
            clamp = input_sample_r - self.last_sample_dr;
            if clamp > self.threshold_d {
                input_sample_r = self.last_sample_dr + self.threshold_d;
            }
            if -clamp > self.threshold_d {
                input_sample_r = self.last_sample_dr - self.threshold_d;
            }
            clamp = input_sample_r - self.last_sample_er;
            if clamp > self.threshold_e {
                input_sample_r = self.last_sample_er + self.threshold_e;
            }
            if -clamp > self.threshold_e {
                input_sample_r = self.last_sample_er - self.threshold_e;
            }
            clamp = input_sample_r - self.last_sample_fr;
            if clamp > self.threshold_f {
                input_sample_r = self.last_sample_fr + self.threshold_f;
            }
            if -clamp > self.threshold_f {
                input_sample_r = self.last_sample_fr - self.threshold_f;
            }
            clamp = input_sample_r - self.last_sample_gr;
            if clamp > self.threshold_g {
                input_sample_r = self.last_sample_gr + self.threshold_g;
            }
            if -clamp > self.threshold_g {
                input_sample_r = self.last_sample_gr - self.threshold_g;
            }
            clamp = input_sample_r - self.last_sample_hr;
            if clamp > self.threshold_h {
                input_sample_r = self.last_sample_hr + self.threshold_h;
            }
            if -clamp > self.threshold_h {
                input_sample_r = self.last_sample_hr - self.threshold_h;
            }
            clamp = input_sample_r - self.last_sample_ir;
            if clamp > self.threshold_i {
                input_sample_r = self.last_sample_ir + self.threshold_i;
            }
            if -clamp > self.threshold_i {
                input_sample_r = self.last_sample_ir - self.threshold_i;
            }
            clamp = input_sample_r - self.last_sample_jr;
            if clamp > self.threshold_j {
                input_sample_r = self.last_sample_jr + self.threshold_j;
            }
            if -clamp > self.threshold_j {
                input_sample_r = self.last_sample_jr - self.threshold_j;
            }
            clamp = input_sample_r - self.last_sample_kr;
            if clamp > self.threshold_k {
                input_sample_r = self.last_sample_kr + self.threshold_k;
            }
            if -clamp > self.threshold_k {
                input_sample_r = self.last_sample_kr - self.threshold_k;
            }
            clamp = input_sample_r - self.last_sample_lr;
            if clamp > self.threshold_l {
                input_sample_r = self.last_sample_lr + self.threshold_l;
            }
            if -clamp > self.threshold_l {
                input_sample_r = self.last_sample_lr - self.threshold_l;
            }
            clamp = input_sample_r - self.last_sample_mr;
            if clamp > self.threshold_m {
                input_sample_r = self.last_sample_mr + self.threshold_m;
            }
            if -clamp > self.threshold_m {
                input_sample_r = self.last_sample_mr - self.threshold_m;
            }
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            input_sample_l = f64::asin(input_sample_l);
            input_sample_r = f64::asin(input_sample_r);
            self.last_sample_mr = self.last_sample_lr;
            self.last_sample_lr = self.last_sample_kr;
            self.last_sample_kr = self.last_sample_jr;
            self.last_sample_jr = self.last_sample_ir;
            self.last_sample_ir = self.last_sample_hr;
            self.last_sample_hr = self.last_sample_gr;
            self.last_sample_gr = self.last_sample_fr;
            self.last_sample_fr = self.last_sample_er;
            self.last_sample_er = self.last_sample_dr;
            self.last_sample_dr = self.last_sample_cr;
            self.last_sample_cr = self.last_sample_br;
            self.last_sample_br = self.last_sample_ar;
            self.last_sample_ar = dry_sample_r;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
