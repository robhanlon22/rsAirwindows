//! Distance2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Distance2",
    "rsdisu",
    &[
        Parameter::new("Atmosph", 0.85),
        Parameter::new("Darken", 0.618),
        Parameter::new("Dry/Wet", 0.618),
    ],
);

#[derive(Debug)]
struct State {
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
    third_sample_l: f64,
    last_sample_l: f64,
    third_sample_r: f64,
    last_sample_r: f64,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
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
            third_sample_l: 0.0,
            last_sample_l: 0.0,
            third_sample_r: 0.0,
            last_sample_r: 0.0,
        };
        state.third_sample_l = state.last_sample_l;
        state.last_sample_r = 0.0;
        state.third_sample_r = state.last_sample_r;
        state
    }
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_atmosph, control_darken, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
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
        let mut softslew = f64::powf(f64::from(control_atmosph), 3.0) * 24.0 + 0.6;
        softslew *= overallscale;
        let filter: f64 = softslew * f64::from(control_darken);
        let secondfilter: f64 = filter / 3.0;
        let thirdfilter: f64 = filter / 5.0;
        let offset_scale = f64::from(control_atmosph) * 0.1618;
        let levelcorrect: f64 = 1.0 + filter / 12.0 * f64::from(control_atmosph);
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            let offset_l: f64 = offset_scale - (self.last_sample_l - input_sample_l);
            let offset_r: f64 = offset_scale - (self.last_sample_r - input_sample_r);
            input_sample_l += offset_l * offset_scale;
            input_sample_l *= wet;
            input_sample_l *= softslew;
            input_sample_r += offset_r * offset_scale;
            input_sample_r *= wet;
            input_sample_r *= softslew;
            let mut clamp: f64 = input_sample_l - self.last_sample_al;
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
            input_sample_l *= levelcorrect;
            input_sample_l /= softslew;
            input_sample_l -= offset_l * offset_scale;
            input_sample_r *= levelcorrect;
            input_sample_r /= softslew;
            input_sample_r -= offset_r * offset_scale;
            input_sample_l += self.third_sample_l * thirdfilter;
            input_sample_l /= thirdfilter + 1.0;
            input_sample_l += self.last_sample_l * secondfilter;
            input_sample_l /= secondfilter + 1.0;
            input_sample_r += self.third_sample_r * thirdfilter;
            input_sample_r /= thirdfilter + 1.0;
            input_sample_r += self.last_sample_r * secondfilter;
            input_sample_r /= secondfilter + 1.0;
            self.third_sample_l = self.last_sample_l;
            self.last_sample_l = input_sample_l;
            input_sample_l *= levelcorrect;
            self.third_sample_r = self.last_sample_r;
            self.last_sample_r = input_sample_r;
            input_sample_r *= levelcorrect;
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
