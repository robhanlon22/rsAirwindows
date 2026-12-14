//! VerbTiny · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "VerbTiny",
    "rsvtny",
    &[
        Parameter::new("Replace", 0.5),
        Parameter::new("Derez", 1.0),
        Parameter::new("Filter", 1.0),
        Parameter::new("Wider", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

const BEZ_AL: usize = 0;
const BEZ_AR: usize = 1;
const BEZ_BL: usize = 2;
const BEZ_BR: usize = 3;
const BEZ_CL: usize = 4;
const BEZ_CR: usize = 5;
const BEZ_SAMP_L: usize = 6;
const BEZ_SAMP_R: usize = 7;
const BEZ_CYCLE: usize = 8;
const D4_A: i32 = 136;
const D4_B: i32 = 52;
const D4_C: i32 = 53;
const D4_D: i32 = 1261;
const D4_E: i32 = 209;
const D4_F: i32 = 473;
const D4_G: i32 = 549;
const D4_H: i32 = 29;
const D4_I: i32 = 92;
const D4_J: i32 = 1137;
const D4_K: i32 = 1406;
const D4_L: i32 = 994;
const D4_M: i32 = 1314;
const D4_N: i32 = 191;
const D4_O: i32 = 1263;
const D4_P: i32 = 103;
#[derive(Debug)]
struct State {
    a4_al: Box<[f64]>,
    a4_bl: [f64; 57],
    a4_cl: [f64; 58],
    a4_dl: Box<[f64]>,
    a4_el: Box<[f64]>,
    a4_fl: Box<[f64]>,
    a4_gl: Box<[f64]>,
    a4_hl: [f64; 34],
    a4_il: [f64; 97],
    a4_jl: Box<[f64]>,
    a4_kl: Box<[f64]>,
    a4_ll: Box<[f64]>,
    a4_ml: Box<[f64]>,
    a4_nl: Box<[f64]>,
    a4_ol: Box<[f64]>,
    a4_pl: [f64; 108],
    a4_ar: Box<[f64]>,
    a4_br: [f64; 57],
    a4_cr: [f64; 58],
    a4_dr: Box<[f64]>,
    a4_er: Box<[f64]>,
    a4_fr: Box<[f64]>,
    a4_gr: Box<[f64]>,
    a4_hr: [f64; 34],
    a4_ir: [f64; 97],
    a4_jr: Box<[f64]>,
    a4_kr: Box<[f64]>,
    a4_lr: Box<[f64]>,
    a4_mr: Box<[f64]>,
    a4_nr: Box<[f64]>,
    a4_or: Box<[f64]>,
    a4_pr: [f64; 108],
    c4_al: i32,
    c4_bl: i32,
    c4_cl: i32,
    c4_dl: i32,
    c4_el: i32,
    c4_fl: i32,
    c4_gl: i32,
    c4_hl: i32,
    c4_il: i32,
    c4_jl: i32,
    c4_kl: i32,
    c4_ll: i32,
    c4_ml: i32,
    c4_nl: i32,
    c4_ol: i32,
    c4_pl: i32,
    c4_ar: i32,
    c4_br: i32,
    c4_cr: i32,
    c4_dr: i32,
    c4_er: i32,
    c4_fr: i32,
    c4_gr: i32,
    c4_hr: i32,
    c4_ir: i32,
    c4_jr: i32,
    c4_kr: i32,
    c4_lr: i32,
    c4_mr: i32,
    c4_nr: i32,
    c4_or: i32,
    c4_pr: i32,
    f4_al: f64,
    f4_bl: f64,
    f4_cl: f64,
    f4_dl: f64,
    f4_dr: f64,
    f4_hr: f64,
    f4_lr: f64,
    f4_pr: f64,
    b4_al: Box<[f64]>,
    b4_bl: [f64; 57],
    b4_cl: [f64; 58],
    b4_dl: Box<[f64]>,
    b4_el: Box<[f64]>,
    b4_fl: Box<[f64]>,
    b4_gl: Box<[f64]>,
    b4_hl: [f64; 34],
    b4_il: [f64; 97],
    b4_jl: Box<[f64]>,
    b4_kl: Box<[f64]>,
    b4_ll: Box<[f64]>,
    b4_ml: Box<[f64]>,
    b4_nl: Box<[f64]>,
    b4_ol: Box<[f64]>,
    b4_pl: [f64; 108],
    b4_ar: Box<[f64]>,
    b4_br: [f64; 57],
    b4_cr: [f64; 58],
    b4_dr: Box<[f64]>,
    b4_er: Box<[f64]>,
    b4_fr: Box<[f64]>,
    b4_gr: Box<[f64]>,
    b4_hr: [f64; 34],
    b4_ir: [f64; 97],
    b4_jr: Box<[f64]>,
    b4_kr: Box<[f64]>,
    b4_lr: Box<[f64]>,
    b4_mr: Box<[f64]>,
    b4_nr: Box<[f64]>,
    b4_or: Box<[f64]>,
    b4_pr: [f64; 108],
    g4_al: f64,
    g4_bl: f64,
    g4_cl: f64,
    g4_dl: f64,
    g4_dr: f64,
    g4_hr: f64,
    g4_lr: f64,
    g4_pr: f64,
    bez: [f64; 9],
    bez_f: [f64; 9],
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        let mut state = Self {
            a4_al: crate::buffer(old.as_deref_mut().map(|s| &mut s.a4_al), 0.0, 141),
            a4_bl: [0.0; 57],
            a4_cl: [0.0; 58],
            a4_dl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a4_dl), 0.0, 1266),
            a4_el: crate::buffer(old.as_deref_mut().map(|s| &mut s.a4_el), 0.0, 214),
            a4_fl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a4_fl), 0.0, 478),
            a4_gl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a4_gl), 0.0, 554),
            a4_hl: [0.0; 34],
            a4_il: [0.0; 97],
            a4_jl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a4_jl), 0.0, 1142),
            a4_kl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a4_kl), 0.0, 1411),
            a4_ll: crate::buffer(old.as_deref_mut().map(|s| &mut s.a4_ll), 0.0, 999),
            a4_ml: crate::buffer(old.as_deref_mut().map(|s| &mut s.a4_ml), 0.0, 1319),
            a4_nl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a4_nl), 0.0, 196),
            a4_ol: crate::buffer(old.as_deref_mut().map(|s| &mut s.a4_ol), 0.0, 1268),
            a4_pl: [0.0; 108],
            a4_ar: crate::buffer(old.as_deref_mut().map(|s| &mut s.a4_ar), 0.0, 141),
            a4_br: [0.0; 57],
            a4_cr: [0.0; 58],
            a4_dr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a4_dr), 0.0, 1266),
            a4_er: crate::buffer(old.as_deref_mut().map(|s| &mut s.a4_er), 0.0, 214),
            a4_fr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a4_fr), 0.0, 478),
            a4_gr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a4_gr), 0.0, 554),
            a4_hr: [0.0; 34],
            a4_ir: [0.0; 97],
            a4_jr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a4_jr), 0.0, 1142),
            a4_kr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a4_kr), 0.0, 1411),
            a4_lr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a4_lr), 0.0, 999),
            a4_mr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a4_mr), 0.0, 1319),
            a4_nr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a4_nr), 0.0, 196),
            a4_or: crate::buffer(old.as_deref_mut().map(|s| &mut s.a4_or), 0.0, 1268),
            a4_pr: [0.0; 108],
            c4_al: 1,
            c4_bl: 1,
            c4_cl: 1,
            c4_dl: 1,
            c4_el: 1,
            c4_fl: 1,
            c4_gl: 1,
            c4_hl: 1,
            c4_il: 1,
            c4_jl: 1,
            c4_kl: 1,
            c4_ll: 1,
            c4_ml: 1,
            c4_nl: 1,
            c4_ol: 1,
            c4_pl: 1,
            c4_ar: 1,
            c4_br: 1,
            c4_cr: 1,
            c4_dr: 1,
            c4_er: 1,
            c4_fr: 1,
            c4_gr: 1,
            c4_hr: 1,
            c4_ir: 1,
            c4_jr: 1,
            c4_kr: 1,
            c4_lr: 1,
            c4_mr: 1,
            c4_nr: 1,
            c4_or: 1,
            c4_pr: 1,
            f4_al: 0.0,
            f4_bl: 0.0,
            f4_cl: 0.0,
            f4_dl: 0.0,
            f4_dr: 0.0,
            f4_hr: 0.0,
            f4_lr: 0.0,
            f4_pr: 0.0,
            b4_al: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_al), 0.0, 141),
            b4_bl: [0.0; 57],
            b4_cl: [0.0; 58],
            b4_dl: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_dl), 0.0, 1266),
            b4_el: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_el), 0.0, 214),
            b4_fl: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_fl), 0.0, 478),
            b4_gl: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_gl), 0.0, 554),
            b4_hl: [0.0; 34],
            b4_il: [0.0; 97],
            b4_jl: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_jl), 0.0, 1142),
            b4_kl: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_kl), 0.0, 1411),
            b4_ll: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_ll), 0.0, 999),
            b4_ml: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_ml), 0.0, 1319),
            b4_nl: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_nl), 0.0, 196),
            b4_ol: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_ol), 0.0, 1268),
            b4_pl: [0.0; 108],
            b4_ar: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_ar), 0.0, 141),
            b4_br: [0.0; 57],
            b4_cr: [0.0; 58],
            b4_dr: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_dr), 0.0, 1266),
            b4_er: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_er), 0.0, 214),
            b4_fr: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_fr), 0.0, 478),
            b4_gr: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_gr), 0.0, 554),
            b4_hr: [0.0; 34],
            b4_ir: [0.0; 97],
            b4_jr: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_jr), 0.0, 1142),
            b4_kr: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_kr), 0.0, 1411),
            b4_lr: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_lr), 0.0, 999),
            b4_mr: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_mr), 0.0, 1319),
            b4_nr: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_nr), 0.0, 196),
            b4_or: crate::buffer(old.map(|s| &mut s.b4_or), 0.0, 1268),
            b4_pr: [0.0; 108],
            g4_al: 0.0,
            g4_bl: 0.0,
            g4_cl: 0.0,
            g4_dl: 0.0,
            g4_dr: 0.0,
            g4_hr: 0.0,
            g4_lr: 0.0,
            g4_pr: 0.0,
            bez: [0.0; 9],
            bez_f: [0.0; 9],
            noise: crate::noise::Stereo::default(),
        };
        state.bez[BEZ_CYCLE] = 1.0;
        state.bez_f[BEZ_CYCLE] = 1.0;
        state
    }
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        if precision.is_single() {
            return self.render_single(sample_rate, params, left, right);
        }
        let control_replace = params[0];
        let control_derez = params[1];
        let control_filter = params[2];
        let control_wider = params[3];
        let control_dry_wet = params[4];
        let overallscale = crate::math::scale(sample_rate);
        let reg4n: f64 =
            0.03125 + (1.0 - f64::powf(1.0 - f64::from(control_replace), 2.0)) * 0.03125;
        let attenuate: f64 = 1.0 - (1.0 - f64::powf(1.0 - f64::from(control_replace), 2.0));
        let mut derez = f64::powf(f64::from(control_derez), 2.0);
        derez = (derez / overallscale).clamp(0.0001, 1.0);
        let bez_fraction: i32 = (1.0 / derez) as i32;
        let mut bez_trim: f64 = f64::from(bez_fraction) / (f64::from(bez_fraction) + 1.0);
        derez = 1.0 / f64::from(bez_fraction);
        bez_trim = 1.0 - derez * bez_trim;
        let mut derez_freq = f64::powf(f64::from(control_filter), 2.0);
        derez_freq = (derez_freq / overallscale).clamp(0.0001, 1.0);
        let bez_freq_fraction: i32 = (1.0 / derez_freq) as i32;
        let mut bez_freq_trim: f64 =
            f64::from(bez_freq_fraction) / (f64::from(bez_freq_fraction) + 1.0);
        derez_freq = 1.0 / f64::from(bez_freq_fraction);
        bez_freq_trim = 1.0 - derez_freq * bez_freq_trim;
        let wider = f64::from(control_wider) * 2.0;
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            self.bez[BEZ_CYCLE] += derez;
            self.bez[BEZ_SAMP_L] += input_sample_l * attenuate * derez;
            self.bez[BEZ_SAMP_R] += input_sample_r * attenuate * derez;
            if self.bez[BEZ_CYCLE] > 1.0 {
                self.bez[BEZ_CYCLE] = 0.0;
                let mut main_sample_l: f64 = self.bez[BEZ_SAMP_L];
                let mut dualmono_sample_l: f64 = self.bez[BEZ_SAMP_R];
                self.a4_al[self.c4_al as usize] = main_sample_l + self.f4_dr * reg4n;
                self.a4_bl[self.c4_bl as usize] = main_sample_l + self.f4_hr * reg4n;
                self.a4_cl[self.c4_cl as usize] = main_sample_l + self.f4_lr * reg4n;
                self.a4_dl[self.c4_dl as usize] = main_sample_l + self.f4_pr * reg4n;
                self.b4_al[self.c4_al as usize] = dualmono_sample_l + self.g4_al * reg4n;
                self.b4_bl[self.c4_bl as usize] = dualmono_sample_l + self.g4_bl * reg4n;
                self.b4_cl[self.c4_cl as usize] = dualmono_sample_l + self.g4_cl * reg4n;
                self.b4_dl[self.c4_dl as usize] = dualmono_sample_l + self.g4_dl * reg4n;
                self.c4_al += 1;
                if self.c4_al < 0 || self.c4_al > D4_A {
                    self.c4_al = 0;
                }
                self.c4_bl += 1;
                if self.c4_bl < 0 || self.c4_bl > D4_B {
                    self.c4_bl = 0;
                }
                self.c4_cl += 1;
                if self.c4_cl < 0 || self.c4_cl > D4_C {
                    self.c4_cl = 0;
                }
                self.c4_dl += 1;
                if self.c4_dl < 0 || self.c4_dl > D4_D {
                    self.c4_dl = 0;
                }
                let mut h_a: f64 = self.a4_al
                    [(self.c4_al - (if self.c4_al > D4_A { D4_A + 1 } else { 0 })) as usize];
                let mut h_b: f64 = self.a4_bl
                    [(self.c4_bl - (if self.c4_bl > D4_B { D4_B + 1 } else { 0 })) as usize];
                let mut h_c: f64 = self.a4_cl
                    [(self.c4_cl - (if self.c4_cl > D4_C { D4_C + 1 } else { 0 })) as usize];
                let mut h_d: f64 = self.a4_dl
                    [(self.c4_dl - (if self.c4_dl > D4_D { D4_D + 1 } else { 0 })) as usize];
                self.a4_el[self.c4_el as usize] = h_a - (h_b + h_c + h_d);
                self.a4_fl[self.c4_fl as usize] = h_b - (h_a + h_c + h_d);
                self.a4_gl[self.c4_gl as usize] = h_c - (h_a + h_b + h_d);
                self.a4_hl[self.c4_hl as usize] = h_d - (h_a + h_b + h_c);
                h_a = self.b4_al
                    [(self.c4_al - (if self.c4_al > D4_A { D4_A + 1 } else { 0 })) as usize];
                h_b = self.b4_bl
                    [(self.c4_bl - (if self.c4_bl > D4_B { D4_B + 1 } else { 0 })) as usize];
                h_c = self.b4_cl
                    [(self.c4_cl - (if self.c4_cl > D4_C { D4_C + 1 } else { 0 })) as usize];
                h_d = self.b4_dl
                    [(self.c4_dl - (if self.c4_dl > D4_D { D4_D + 1 } else { 0 })) as usize];
                self.b4_el[self.c4_el as usize] = h_a - (h_b + h_c + h_d);
                self.b4_fl[self.c4_fl as usize] = h_b - (h_a + h_c + h_d);
                self.b4_gl[self.c4_gl as usize] = h_c - (h_a + h_b + h_d);
                self.b4_hl[self.c4_hl as usize] = h_d - (h_a + h_b + h_c);
                self.c4_el += 1;
                if self.c4_el < 0 || self.c4_el > D4_E {
                    self.c4_el = 0;
                }
                self.c4_fl += 1;
                if self.c4_fl < 0 || self.c4_fl > D4_F {
                    self.c4_fl = 0;
                }
                self.c4_gl += 1;
                if self.c4_gl < 0 || self.c4_gl > D4_G {
                    self.c4_gl = 0;
                }
                self.c4_hl += 1;
                if self.c4_hl < 0 || self.c4_hl > D4_H {
                    self.c4_hl = 0;
                }
                h_a = self.a4_el
                    [(self.c4_el - (if self.c4_el > D4_E { D4_E + 1 } else { 0 })) as usize];
                h_b = self.a4_fl
                    [(self.c4_fl - (if self.c4_fl > D4_F { D4_F + 1 } else { 0 })) as usize];
                h_c = self.a4_gl
                    [(self.c4_gl - (if self.c4_gl > D4_G { D4_G + 1 } else { 0 })) as usize];
                h_d = self.a4_hl
                    [(self.c4_hl - (if self.c4_hl > D4_H { D4_H + 1 } else { 0 })) as usize];
                self.a4_il[self.c4_il as usize] = h_a - (h_b + h_c + h_d);
                self.a4_jl[self.c4_jl as usize] = h_b - (h_a + h_c + h_d);
                self.a4_kl[self.c4_kl as usize] = h_c - (h_a + h_b + h_d);
                self.a4_ll[self.c4_ll as usize] = h_d - (h_a + h_b + h_c);
                h_a = self.b4_el
                    [(self.c4_el - (if self.c4_el > D4_E { D4_E + 1 } else { 0 })) as usize];
                h_b = self.b4_fl
                    [(self.c4_fl - (if self.c4_fl > D4_F { D4_F + 1 } else { 0 })) as usize];
                h_c = self.b4_gl
                    [(self.c4_gl - (if self.c4_gl > D4_G { D4_G + 1 } else { 0 })) as usize];
                h_d = self.b4_hl
                    [(self.c4_hl - (if self.c4_hl > D4_H { D4_H + 1 } else { 0 })) as usize];
                self.b4_il[self.c4_il as usize] = h_a - (h_b + h_c + h_d);
                self.b4_jl[self.c4_jl as usize] = h_b - (h_a + h_c + h_d);
                self.b4_kl[self.c4_kl as usize] = h_c - (h_a + h_b + h_d);
                self.b4_ll[self.c4_ll as usize] = h_d - (h_a + h_b + h_c);
                self.c4_il += 1;
                if self.c4_il < 0 || self.c4_il > D4_I {
                    self.c4_il = 0;
                }
                self.c4_jl += 1;
                if self.c4_jl < 0 || self.c4_jl > D4_J {
                    self.c4_jl = 0;
                }
                self.c4_kl += 1;
                if self.c4_kl < 0 || self.c4_kl > D4_K {
                    self.c4_kl = 0;
                }
                self.c4_ll += 1;
                if self.c4_ll < 0 || self.c4_ll > D4_L {
                    self.c4_ll = 0;
                }
                h_a = self.a4_il
                    [(self.c4_il - (if self.c4_il > D4_I { D4_I + 1 } else { 0 })) as usize];
                h_b = self.a4_jl
                    [(self.c4_jl - (if self.c4_jl > D4_J { D4_J + 1 } else { 0 })) as usize];
                h_c = self.a4_kl
                    [(self.c4_kl - (if self.c4_kl > D4_K { D4_K + 1 } else { 0 })) as usize];
                h_d = self.a4_ll
                    [(self.c4_ll - (if self.c4_ll > D4_L { D4_L + 1 } else { 0 })) as usize];
                self.a4_ml[self.c4_ml as usize] = h_a - (h_b + h_c + h_d);
                self.a4_nl[self.c4_nl as usize] = h_b - (h_a + h_c + h_d);
                self.a4_ol[self.c4_ol as usize] = h_c - (h_a + h_b + h_d);
                self.a4_pl[self.c4_pl as usize] = h_d - (h_a + h_b + h_c);
                h_a = self.b4_il
                    [(self.c4_il - (if self.c4_il > D4_I { D4_I + 1 } else { 0 })) as usize];
                h_b = self.b4_jl
                    [(self.c4_jl - (if self.c4_jl > D4_J { D4_J + 1 } else { 0 })) as usize];
                h_c = self.b4_kl
                    [(self.c4_kl - (if self.c4_kl > D4_K { D4_K + 1 } else { 0 })) as usize];
                h_d = self.b4_ll
                    [(self.c4_ll - (if self.c4_ll > D4_L { D4_L + 1 } else { 0 })) as usize];
                self.b4_ml[self.c4_ml as usize] = h_a - (h_b + h_c + h_d);
                self.b4_nl[self.c4_nl as usize] = h_b - (h_a + h_c + h_d);
                self.b4_ol[self.c4_ol as usize] = h_c - (h_a + h_b + h_d);
                self.b4_pl[self.c4_pl as usize] = h_d - (h_a + h_b + h_c);
                self.c4_ml += 1;
                if self.c4_ml < 0 || self.c4_ml > D4_M {
                    self.c4_ml = 0;
                }
                self.c4_nl += 1;
                if self.c4_nl < 0 || self.c4_nl > D4_N {
                    self.c4_nl = 0;
                }
                self.c4_ol += 1;
                if self.c4_ol < 0 || self.c4_ol > D4_O {
                    self.c4_ol = 0;
                }
                self.c4_pl += 1;
                if self.c4_pl < 0 || self.c4_pl > D4_P {
                    self.c4_pl = 0;
                }
                h_a = self.a4_ml
                    [(self.c4_ml - (if self.c4_ml > D4_M { D4_M + 1 } else { 0 })) as usize];
                h_b = self.a4_nl
                    [(self.c4_nl - (if self.c4_nl > D4_N { D4_N + 1 } else { 0 })) as usize];
                h_c = self.a4_ol
                    [(self.c4_ol - (if self.c4_ol > D4_O { D4_O + 1 } else { 0 })) as usize];
                h_d = self.a4_pl
                    [(self.c4_pl - (if self.c4_pl > D4_P { D4_P + 1 } else { 0 })) as usize];
                self.f4_al = h_a - (h_b + h_c + h_d);
                self.f4_bl = h_b - (h_a + h_c + h_d);
                self.f4_cl = h_c - (h_a + h_b + h_d);
                self.f4_dl = h_d - (h_a + h_b + h_c);
                main_sample_l = (h_a + h_b + h_c + h_d) * 0.125;
                h_a = self.b4_ml
                    [(self.c4_ml - (if self.c4_ml > D4_M { D4_M + 1 } else { 0 })) as usize];
                h_b = self.b4_nl
                    [(self.c4_nl - (if self.c4_nl > D4_N { D4_N + 1 } else { 0 })) as usize];
                h_c = self.b4_ol
                    [(self.c4_ol - (if self.c4_ol > D4_O { D4_O + 1 } else { 0 })) as usize];
                h_d = self.b4_pl
                    [(self.c4_pl - (if self.c4_pl > D4_P { D4_P + 1 } else { 0 })) as usize];
                self.g4_al = h_a - (h_b + h_c + h_d);
                self.g4_bl = h_b - (h_a + h_c + h_d);
                self.g4_cl = h_c - (h_a + h_b + h_d);
                self.g4_dl = h_d - (h_a + h_b + h_c);
                dualmono_sample_l = (h_a + h_b + h_c + h_d) * 0.125;
                let mut main_sample_r: f64 = self.bez[BEZ_SAMP_R];
                let mut dualmono_sample_r: f64 = self.bez[BEZ_SAMP_L];
                self.a4_dr[self.c4_dr as usize] = main_sample_r + self.f4_al * reg4n;
                self.a4_hr[self.c4_hr as usize] = main_sample_r + self.f4_bl * reg4n;
                self.a4_lr[self.c4_lr as usize] = main_sample_r + self.f4_cl * reg4n;
                self.a4_pr[self.c4_pr as usize] = main_sample_r + self.f4_dl * reg4n;
                self.b4_dr[self.c4_dr as usize] = dualmono_sample_r + self.g4_dr * reg4n;
                self.b4_hr[self.c4_hr as usize] = dualmono_sample_r + self.g4_hr * reg4n;
                self.b4_lr[self.c4_lr as usize] = dualmono_sample_r + self.g4_lr * reg4n;
                self.b4_pr[self.c4_pr as usize] = dualmono_sample_r + self.g4_pr * reg4n;
                self.c4_dr += 1;
                if self.c4_dr < 0 || self.c4_dr > D4_D {
                    self.c4_dr = 0;
                }
                self.c4_hr += 1;
                if self.c4_hr < 0 || self.c4_hr > D4_H {
                    self.c4_hr = 0;
                }
                self.c4_lr += 1;
                if self.c4_lr < 0 || self.c4_lr > D4_L {
                    self.c4_lr = 0;
                }
                self.c4_pr += 1;
                if self.c4_pr < 0 || self.c4_pr > D4_P {
                    self.c4_pr = 0;
                }
                h_a = self.a4_dr
                    [(self.c4_dr - (if self.c4_dr > D4_D { D4_D + 1 } else { 0 })) as usize];
                h_b = self.a4_hr
                    [(self.c4_hr - (if self.c4_hr > D4_H { D4_H + 1 } else { 0 })) as usize];
                h_c = self.a4_lr
                    [(self.c4_lr - (if self.c4_lr > D4_L { D4_L + 1 } else { 0 })) as usize];
                h_d = self.a4_pr
                    [(self.c4_pr - (if self.c4_pr > D4_P { D4_P + 1 } else { 0 })) as usize];
                self.a4_cr[self.c4_cr as usize] = h_a - (h_b + h_c + h_d);
                self.a4_gr[self.c4_gr as usize] = h_b - (h_a + h_c + h_d);
                self.a4_kr[self.c4_kr as usize] = h_c - (h_a + h_b + h_d);
                self.a4_or[self.c4_or as usize] = h_d - (h_a + h_b + h_c);
                h_a = self.b4_dr
                    [(self.c4_dr - (if self.c4_dr > D4_D { D4_D + 1 } else { 0 })) as usize];
                h_b = self.b4_hr
                    [(self.c4_hr - (if self.c4_hr > D4_H { D4_H + 1 } else { 0 })) as usize];
                h_c = self.b4_lr
                    [(self.c4_lr - (if self.c4_lr > D4_L { D4_L + 1 } else { 0 })) as usize];
                h_d = self.b4_pr
                    [(self.c4_pr - (if self.c4_pr > D4_P { D4_P + 1 } else { 0 })) as usize];
                self.b4_cr[self.c4_cr as usize] = h_a - (h_b + h_c + h_d);
                self.b4_gr[self.c4_gr as usize] = h_b - (h_a + h_c + h_d);
                self.b4_kr[self.c4_kr as usize] = h_c - (h_a + h_b + h_d);
                self.b4_or[self.c4_or as usize] = h_d - (h_a + h_b + h_c);
                self.c4_cr += 1;
                if self.c4_cr < 0 || self.c4_cr > D4_C {
                    self.c4_cr = 0;
                }
                self.c4_gr += 1;
                if self.c4_gr < 0 || self.c4_gr > D4_G {
                    self.c4_gr = 0;
                }
                self.c4_kr += 1;
                if self.c4_kr < 0 || self.c4_kr > D4_K {
                    self.c4_kr = 0;
                }
                self.c4_or += 1;
                if self.c4_or < 0 || self.c4_or > D4_O {
                    self.c4_or = 0;
                }
                h_a = self.a4_cr
                    [(self.c4_cr - (if self.c4_cr > D4_C { D4_C + 1 } else { 0 })) as usize];
                h_b = self.a4_gr
                    [(self.c4_gr - (if self.c4_gr > D4_G { D4_G + 1 } else { 0 })) as usize];
                h_c = self.a4_kr
                    [(self.c4_kr - (if self.c4_kr > D4_K { D4_K + 1 } else { 0 })) as usize];
                h_d = self.a4_or
                    [(self.c4_or - (if self.c4_or > D4_O { D4_O + 1 } else { 0 })) as usize];
                self.a4_br[self.c4_br as usize] = h_a - (h_b + h_c + h_d);
                self.a4_fr[self.c4_fr as usize] = h_b - (h_a + h_c + h_d);
                self.a4_jr[self.c4_jr as usize] = h_c - (h_a + h_b + h_d);
                self.a4_nr[self.c4_nr as usize] = h_d - (h_a + h_b + h_c);
                h_a = self.b4_cr
                    [(self.c4_cr - (if self.c4_cr > D4_C { D4_C + 1 } else { 0 })) as usize];
                h_b = self.b4_gr
                    [(self.c4_gr - (if self.c4_gr > D4_G { D4_G + 1 } else { 0 })) as usize];
                h_c = self.b4_kr
                    [(self.c4_kr - (if self.c4_kr > D4_K { D4_K + 1 } else { 0 })) as usize];
                h_d = self.b4_or
                    [(self.c4_or - (if self.c4_or > D4_O { D4_O + 1 } else { 0 })) as usize];
                self.b4_br[self.c4_br as usize] = h_a - (h_b + h_c + h_d);
                self.b4_fr[self.c4_fr as usize] = h_b - (h_a + h_c + h_d);
                self.b4_jr[self.c4_jr as usize] = h_c - (h_a + h_b + h_d);
                self.b4_nr[self.c4_nr as usize] = h_d - (h_a + h_b + h_c);
                self.c4_br += 1;
                if self.c4_br < 0 || self.c4_br > D4_B {
                    self.c4_br = 0;
                }
                self.c4_fr += 1;
                if self.c4_fr < 0 || self.c4_fr > D4_F {
                    self.c4_fr = 0;
                }
                self.c4_jr += 1;
                if self.c4_jr < 0 || self.c4_jr > D4_J {
                    self.c4_jr = 0;
                }
                self.c4_nr += 1;
                if self.c4_nr < 0 || self.c4_nr > D4_N {
                    self.c4_nr = 0;
                }
                h_a = self.a4_br
                    [(self.c4_br - (if self.c4_br > D4_B { D4_B + 1 } else { 0 })) as usize];
                h_b = self.a4_fr
                    [(self.c4_fr - (if self.c4_fr > D4_F { D4_F + 1 } else { 0 })) as usize];
                h_c = self.a4_jr
                    [(self.c4_jr - (if self.c4_jr > D4_J { D4_J + 1 } else { 0 })) as usize];
                h_d = self.a4_nr
                    [(self.c4_nr - (if self.c4_nr > D4_N { D4_N + 1 } else { 0 })) as usize];
                self.a4_ar[self.c4_ar as usize] = h_a - (h_b + h_c + h_d);
                self.a4_er[self.c4_er as usize] = h_b - (h_a + h_c + h_d);
                self.a4_ir[self.c4_ir as usize] = h_c - (h_a + h_b + h_d);
                self.a4_mr[self.c4_mr as usize] = h_d - (h_a + h_b + h_c);
                h_a = self.b4_br
                    [(self.c4_br - (if self.c4_br > D4_B { D4_B + 1 } else { 0 })) as usize];
                h_b = self.b4_fr
                    [(self.c4_fr - (if self.c4_fr > D4_F { D4_F + 1 } else { 0 })) as usize];
                h_c = self.b4_jr
                    [(self.c4_jr - (if self.c4_jr > D4_J { D4_J + 1 } else { 0 })) as usize];
                h_d = self.b4_nr
                    [(self.c4_nr - (if self.c4_nr > D4_N { D4_N + 1 } else { 0 })) as usize];
                self.b4_ar[self.c4_ar as usize] = h_a - (h_b + h_c + h_d);
                self.b4_er[self.c4_er as usize] = h_b - (h_a + h_c + h_d);
                self.b4_ir[self.c4_ir as usize] = h_c - (h_a + h_b + h_d);
                self.b4_mr[self.c4_mr as usize] = h_d - (h_a + h_b + h_c);
                self.c4_ar += 1;
                if self.c4_ar < 0 || self.c4_ar > D4_A {
                    self.c4_ar = 0;
                }
                self.c4_er += 1;
                if self.c4_er < 0 || self.c4_er > D4_E {
                    self.c4_er = 0;
                }
                self.c4_ir += 1;
                if self.c4_ir < 0 || self.c4_ir > D4_I {
                    self.c4_ir = 0;
                }
                self.c4_mr += 1;
                if self.c4_mr < 0 || self.c4_mr > D4_M {
                    self.c4_mr = 0;
                }
                h_a = self.a4_ar
                    [(self.c4_ar - (if self.c4_ar > D4_A { D4_A + 1 } else { 0 })) as usize];
                h_b = self.a4_er
                    [(self.c4_er - (if self.c4_er > D4_E { D4_E + 1 } else { 0 })) as usize];
                h_c = self.a4_ir
                    [(self.c4_ir - (if self.c4_ir > D4_I { D4_I + 1 } else { 0 })) as usize];
                h_d = self.a4_mr
                    [(self.c4_mr - (if self.c4_mr > D4_M { D4_M + 1 } else { 0 })) as usize];
                self.f4_dr = h_a - (h_b + h_c + h_d);
                self.f4_hr = h_b - (h_a + h_c + h_d);
                self.f4_lr = h_c - (h_a + h_b + h_d);
                self.f4_pr = h_d - (h_a + h_b + h_c);
                main_sample_r = (h_a + h_b + h_c + h_d) * 0.125;
                h_a = self.b4_ar
                    [(self.c4_ar - (if self.c4_ar > D4_A { D4_A + 1 } else { 0 })) as usize];
                h_b = self.b4_er
                    [(self.c4_er - (if self.c4_er > D4_E { D4_E + 1 } else { 0 })) as usize];
                h_c = self.b4_ir
                    [(self.c4_ir - (if self.c4_ir > D4_I { D4_I + 1 } else { 0 })) as usize];
                h_d = self.b4_mr
                    [(self.c4_mr - (if self.c4_mr > D4_M { D4_M + 1 } else { 0 })) as usize];
                self.g4_dr = h_a - (h_b + h_c + h_d);
                self.g4_hr = h_b - (h_a + h_c + h_d);
                self.g4_lr = h_c - (h_a + h_b + h_d);
                self.g4_pr = h_d - (h_a + h_b + h_c);
                dualmono_sample_r = (h_a + h_b + h_c + h_d) * 0.125;
                if wider < 1.0 {
                    input_sample_l = dualmono_sample_r * wider + main_sample_l * (1.0 - wider);
                    input_sample_r = dualmono_sample_l * wider + main_sample_r * (1.0 - wider);
                } else {
                    input_sample_l =
                        dualmono_sample_r * (2.0 - wider) + main_sample_l * (wider - 1.0);
                    input_sample_r =
                        dualmono_sample_l * (2.0 - wider) + -main_sample_r * (wider - 1.0);
                }
                self.bez[BEZ_CL] = self.bez[BEZ_BL];
                self.bez[BEZ_BL] = self.bez[BEZ_AL];
                self.bez[BEZ_AL] = input_sample_l;
                self.bez[BEZ_SAMP_L] = 0.0;
                self.bez[BEZ_CR] = self.bez[BEZ_BR];
                self.bez[BEZ_BR] = self.bez[BEZ_AR];
                self.bez[BEZ_AR] = input_sample_r;
                self.bez[BEZ_SAMP_R] = 0.0;
            }
            let mut x_: f64 = self.bez[BEZ_CYCLE] * bez_trim;
            let cbl: f64 = self.bez[BEZ_CL] * (1.0 - x_) + self.bez[BEZ_BL] * x_;
            let cbr: f64 = self.bez[BEZ_CR] * (1.0 - x_) + self.bez[BEZ_BR] * x_;
            let bal: f64 = self.bez[BEZ_BL] * (1.0 - x_) + self.bez[BEZ_AL] * x_;
            let bar: f64 = self.bez[BEZ_BR] * (1.0 - x_) + self.bez[BEZ_AR] * x_;
            input_sample_l = (self.bez[BEZ_BL] + cbl * (1.0 - x_) + bal * x_) * -0.25;
            input_sample_r = (self.bez[BEZ_BR] + cbr * (1.0 - x_) + bar * x_) * -0.25;
            self.bez_f[BEZ_CYCLE] += derez_freq;
            self.bez_f[BEZ_SAMP_L] += input_sample_l * derez_freq;
            self.bez_f[BEZ_SAMP_R] += input_sample_r * derez_freq;
            if self.bez_f[BEZ_CYCLE] > 1.0 {
                self.bez_f[BEZ_CYCLE] = 0.0;
                self.bez_f[BEZ_CL] = self.bez_f[BEZ_BL];
                self.bez_f[BEZ_BL] = self.bez_f[BEZ_AL];
                self.bez_f[BEZ_AL] = self.bez_f[BEZ_SAMP_L];
                self.bez_f[BEZ_SAMP_L] = 0.0;
                self.bez_f[BEZ_CR] = self.bez_f[BEZ_BR];
                self.bez_f[BEZ_BR] = self.bez_f[BEZ_AR];
                self.bez_f[BEZ_AR] = self.bez_f[BEZ_SAMP_R];
                self.bez_f[BEZ_SAMP_R] = 0.0;
            }
            x_ = self.bez_f[BEZ_CYCLE] * bez_freq_trim;
            let cb_lfreq: f64 = self.bez_f[BEZ_CL] * (1.0 - x_) + self.bez_f[BEZ_BL] * x_;
            let ba_lfreq: f64 = self.bez_f[BEZ_BL] * (1.0 - x_) + self.bez_f[BEZ_AL] * x_;
            input_sample_l = (self.bez_f[BEZ_BL] + cb_lfreq * (1.0 - x_) + ba_lfreq * x_) * 0.25;
            let cb_rfreq: f64 = self.bez_f[BEZ_CR] * (1.0 - x_) + self.bez_f[BEZ_BR] * x_;
            let ba_rfreq: f64 = self.bez_f[BEZ_BR] * (1.0 - x_) + self.bez_f[BEZ_AR] * x_;
            input_sample_r = (self.bez_f[BEZ_BR] + cb_rfreq * (1.0 - x_) + ba_rfreq * x_) * 0.25;
            input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
            input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            crate::noise::xorshift(&mut self.noise.left);
            crate::noise::xorshift(&mut self.noise.right);
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
// This processor has distinct arithmetic in the original float path.
impl State {
    fn render_single(
        &mut self,
        sample_rate: f64,
        params: &[f32],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let control_replace = params[0];
        let control_derez = params[1];
        let control_filter = params[2];
        let control_wider = params[3];
        let control_dry_wet = params[4];
        let overallscale = crate::math::scale(sample_rate);
        let reg4n: f64 =
            0.03125 + (1.0 - f64::powf(1.0 - f64::from(control_replace), 2.0)) * 0.03125;
        let attenuate: f64 = 1.0 - (1.0 - f64::powf(1.0 - f64::from(control_replace), 2.0));
        let mut derez = f64::powf(f64::from(control_derez), 2.0);
        derez = (derez / overallscale).clamp(0.0001, 1.0);
        let bez_fraction: i32 = (1.0 / derez) as i32;
        let mut bez_trim: f64 = f64::from(bez_fraction) / (f64::from(bez_fraction) + 1.0);
        derez = 1.0 / f64::from(bez_fraction);
        bez_trim = 1.0 - derez * bez_trim;
        let mut derez_freq = f64::powf(f64::from(control_filter), 2.0);
        derez_freq = (derez_freq / overallscale).clamp(0.0001, 1.0);
        let bez_freq_fraction: i32 = (1.0 / derez_freq) as i32;
        let mut bez_freq_trim: f64 =
            f64::from(bez_freq_fraction) / (f64::from(bez_freq_fraction) + 1.0);
        derez_freq = 1.0 / f64::from(bez_freq_fraction);
        bez_freq_trim = 1.0 - derez_freq * bez_freq_trim;
        let wider = f64::from(control_wider) * 2.0;
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            self.bez[BEZ_CYCLE] += derez;
            self.bez[BEZ_SAMP_L] += input_sample_l * attenuate * derez;
            self.bez[BEZ_SAMP_R] += input_sample_r * attenuate * derez;
            if self.bez[BEZ_CYCLE] > 1.0 {
                self.bez[BEZ_CYCLE] = 0.0;
                let mut main_sample_l: f64 = self.bez[BEZ_SAMP_L];
                let mut dualmono_sample_l: f64 = self.bez[BEZ_SAMP_R];
                self.a4_al[self.c4_al as usize] = main_sample_l + self.f4_dr * reg4n;
                self.a4_bl[self.c4_bl as usize] = main_sample_l + self.f4_hr * reg4n;
                self.a4_cl[self.c4_cl as usize] = main_sample_l + self.f4_lr * reg4n;
                self.a4_dl[self.c4_dl as usize] = main_sample_l + self.f4_pr * reg4n;
                self.b4_al[self.c4_al as usize] = dualmono_sample_l + self.g4_al * reg4n;
                self.b4_bl[self.c4_bl as usize] = dualmono_sample_l + self.g4_bl * reg4n;
                self.b4_cl[self.c4_cl as usize] = dualmono_sample_l + self.g4_cl * reg4n;
                self.b4_dl[self.c4_dl as usize] = dualmono_sample_l + self.g4_dl * reg4n;
                self.c4_al += 1;
                if self.c4_al < 0 || self.c4_al > D4_A {
                    self.c4_al = 0;
                }
                self.c4_bl += 1;
                if self.c4_bl < 0 || self.c4_bl > D4_B {
                    self.c4_bl = 0;
                }
                self.c4_cl += 1;
                if self.c4_cl < 0 || self.c4_cl > D4_C {
                    self.c4_cl = 0;
                }
                self.c4_dl += 1;
                if self.c4_dl < 0 || self.c4_dl > D4_D {
                    self.c4_dl = 0;
                }
                let mut h_a: f64 = self.a4_al
                    [(self.c4_al - (if self.c4_al > D4_A { D4_A + 1 } else { 0 })) as usize];
                let mut h_b: f64 = self.a4_bl
                    [(self.c4_bl - (if self.c4_bl > D4_B { D4_B + 1 } else { 0 })) as usize];
                let mut h_c: f64 = self.a4_cl
                    [(self.c4_cl - (if self.c4_cl > D4_C { D4_C + 1 } else { 0 })) as usize];
                let mut h_d: f64 = self.a4_dl
                    [(self.c4_dl - (if self.c4_dl > D4_D { D4_D + 1 } else { 0 })) as usize];
                self.a4_el[self.c4_el as usize] = h_a - (h_b + h_c + h_d);
                self.a4_fl[self.c4_fl as usize] = h_b - (h_a + h_c + h_d);
                self.a4_gl[self.c4_gl as usize] = h_c - (h_a + h_b + h_d);
                self.a4_hl[self.c4_hl as usize] = h_d - (h_a + h_b + h_c);
                h_a = self.b4_al
                    [(self.c4_al - (if self.c4_al > D4_A { D4_A + 1 } else { 0 })) as usize];
                h_b = self.b4_bl
                    [(self.c4_bl - (if self.c4_bl > D4_B { D4_B + 1 } else { 0 })) as usize];
                h_c = self.b4_cl
                    [(self.c4_cl - (if self.c4_cl > D4_C { D4_C + 1 } else { 0 })) as usize];
                h_d = self.b4_dl
                    [(self.c4_dl - (if self.c4_dl > D4_D { D4_D + 1 } else { 0 })) as usize];
                self.b4_el[self.c4_el as usize] = h_a - (h_b + h_c + h_d);
                self.b4_fl[self.c4_fl as usize] = h_b - (h_a + h_c + h_d);
                self.b4_gl[self.c4_gl as usize] = h_c - (h_a + h_b + h_d);
                self.b4_hl[self.c4_hl as usize] = h_d - (h_a + h_b + h_c);
                self.c4_el += 1;
                if self.c4_el < 0 || self.c4_el > D4_E {
                    self.c4_el = 0;
                }
                self.c4_fl += 1;
                if self.c4_fl < 0 || self.c4_fl > D4_F {
                    self.c4_fl = 0;
                }
                self.c4_gl += 1;
                if self.c4_gl < 0 || self.c4_gl > D4_G {
                    self.c4_gl = 0;
                }
                self.c4_hl += 1;
                if self.c4_hl < 0 || self.c4_hl > D4_H {
                    self.c4_hl = 0;
                }
                h_a = self.a4_el
                    [(self.c4_el - (if self.c4_el > D4_E { D4_E + 1 } else { 0 })) as usize];
                h_b = self.a4_fl
                    [(self.c4_fl - (if self.c4_fl > D4_F { D4_F + 1 } else { 0 })) as usize];
                h_c = self.a4_gl
                    [(self.c4_gl - (if self.c4_gl > D4_G { D4_G + 1 } else { 0 })) as usize];
                h_d = self.a4_hl
                    [(self.c4_hl - (if self.c4_hl > D4_H { D4_H + 1 } else { 0 })) as usize];
                self.a4_il[self.c4_il as usize] = h_a - (h_b + h_c + h_d);
                self.a4_jl[self.c4_jl as usize] = h_b - (h_a + h_c + h_d);
                self.a4_kl[self.c4_kl as usize] = h_c - (h_a + h_b + h_d);
                self.a4_ll[self.c4_ll as usize] = h_d - (h_a + h_b + h_c);
                h_a = self.b4_el
                    [(self.c4_el - (if self.c4_el > D4_E { D4_E + 1 } else { 0 })) as usize];
                h_b = self.b4_fl
                    [(self.c4_fl - (if self.c4_fl > D4_F { D4_F + 1 } else { 0 })) as usize];
                h_c = self.b4_gl
                    [(self.c4_gl - (if self.c4_gl > D4_G { D4_G + 1 } else { 0 })) as usize];
                h_d = self.b4_hl
                    [(self.c4_hl - (if self.c4_hl > D4_H { D4_H + 1 } else { 0 })) as usize];
                self.b4_il[self.c4_il as usize] = h_a - (h_b + h_c + h_d);
                self.b4_jl[self.c4_jl as usize] = h_b - (h_a + h_c + h_d);
                self.b4_kl[self.c4_kl as usize] = h_c - (h_a + h_b + h_d);
                self.b4_ll[self.c4_ll as usize] = h_d - (h_a + h_b + h_c);
                self.c4_il += 1;
                if self.c4_il < 0 || self.c4_il > D4_I {
                    self.c4_il = 0;
                }
                self.c4_jl += 1;
                if self.c4_jl < 0 || self.c4_jl > D4_J {
                    self.c4_jl = 0;
                }
                self.c4_kl += 1;
                if self.c4_kl < 0 || self.c4_kl > D4_K {
                    self.c4_kl = 0;
                }
                self.c4_ll += 1;
                if self.c4_ll < 0 || self.c4_ll > D4_L {
                    self.c4_ll = 0;
                }
                h_a = self.a4_il
                    [(self.c4_il - (if self.c4_il > D4_I { D4_I + 1 } else { 0 })) as usize];
                h_b = self.a4_jl
                    [(self.c4_jl - (if self.c4_jl > D4_J { D4_J + 1 } else { 0 })) as usize];
                h_c = self.a4_kl
                    [(self.c4_kl - (if self.c4_kl > D4_K { D4_K + 1 } else { 0 })) as usize];
                h_d = self.a4_ll
                    [(self.c4_ll - (if self.c4_ll > D4_L { D4_L + 1 } else { 0 })) as usize];
                self.a4_ml[self.c4_ml as usize] = h_a - (h_b + h_c + h_d);
                self.a4_nl[self.c4_nl as usize] = h_b - (h_a + h_c + h_d);
                self.a4_ol[self.c4_ol as usize] = h_c - (h_a + h_b + h_d);
                self.a4_pl[self.c4_pl as usize] = h_d - (h_a + h_b + h_c);
                h_a = self.b4_il
                    [(self.c4_il - (if self.c4_il > D4_I { D4_I + 1 } else { 0 })) as usize];
                h_b = self.b4_jl
                    [(self.c4_jl - (if self.c4_jl > D4_J { D4_J + 1 } else { 0 })) as usize];
                h_c = self.b4_kl
                    [(self.c4_kl - (if self.c4_kl > D4_K { D4_K + 1 } else { 0 })) as usize];
                h_d = self.b4_ll
                    [(self.c4_ll - (if self.c4_ll > D4_L { D4_L + 1 } else { 0 })) as usize];
                self.b4_ml[self.c4_ml as usize] = h_a - (h_b + h_c + h_d);
                self.b4_nl[self.c4_nl as usize] = h_b - (h_a + h_c + h_d);
                self.b4_ol[self.c4_ol as usize] = h_c - (h_a + h_b + h_d);
                self.b4_pl[self.c4_pl as usize] = h_d - (h_a + h_b + h_c);
                self.c4_ml += 1;
                if self.c4_ml < 0 || self.c4_ml > D4_M {
                    self.c4_ml = 0;
                }
                self.c4_nl += 1;
                if self.c4_nl < 0 || self.c4_nl > D4_N {
                    self.c4_nl = 0;
                }
                self.c4_ol += 1;
                if self.c4_ol < 0 || self.c4_ol > D4_O {
                    self.c4_ol = 0;
                }
                self.c4_pl += 1;
                if self.c4_pl < 0 || self.c4_pl > D4_P {
                    self.c4_pl = 0;
                }
                h_a = self.a4_ml
                    [(self.c4_ml - (if self.c4_ml > D4_M { D4_M + 1 } else { 0 })) as usize];
                h_b = self.a4_nl
                    [(self.c4_nl - (if self.c4_nl > D4_N { D4_N + 1 } else { 0 })) as usize];
                h_c = self.a4_ol
                    [(self.c4_ol - (if self.c4_ol > D4_O { D4_O + 1 } else { 0 })) as usize];
                h_d = self.a4_pl
                    [(self.c4_pl - (if self.c4_pl > D4_P { D4_P + 1 } else { 0 })) as usize];
                self.f4_al = h_a - (h_b + h_c + h_d);
                self.f4_bl = h_b - (h_a + h_c + h_d);
                self.f4_cl = h_c - (h_a + h_b + h_d);
                self.f4_dl = h_d - (h_a + h_b + h_c);
                main_sample_l = (h_a + h_b + h_c + h_d) * 0.125;
                h_a = self.b4_ml
                    [(self.c4_ml - (if self.c4_ml > D4_M { D4_M + 1 } else { 0 })) as usize];
                h_b = self.b4_nl
                    [(self.c4_nl - (if self.c4_nl > D4_N { D4_N + 1 } else { 0 })) as usize];
                h_c = self.b4_ol
                    [(self.c4_ol - (if self.c4_ol > D4_O { D4_O + 1 } else { 0 })) as usize];
                h_d = self.b4_pl
                    [(self.c4_pl - (if self.c4_pl > D4_P { D4_P + 1 } else { 0 })) as usize];
                self.g4_al = h_a - (h_b + h_c + h_d);
                self.g4_bl = h_b - (h_a + h_c + h_d);
                self.g4_cl = h_c - (h_a + h_b + h_d);
                self.g4_dl = h_d - (h_a + h_b + h_c);
                dualmono_sample_l = (h_a + h_b + h_c + h_d) * 0.125;
                let mut main_sample_r: f64 = self.bez[BEZ_SAMP_R];
                let mut dualmono_sample_r: f64 = self.bez[BEZ_SAMP_L];
                self.a4_dr[self.c4_dr as usize] = main_sample_r + self.f4_al * reg4n;
                self.a4_hr[self.c4_hr as usize] = main_sample_r + self.f4_bl * reg4n;
                self.a4_lr[self.c4_lr as usize] = main_sample_r + self.f4_cl * reg4n;
                self.a4_pr[self.c4_pr as usize] = main_sample_r + self.f4_dl * reg4n;
                self.b4_dr[self.c4_dr as usize] = dualmono_sample_r + self.g4_dr * reg4n;
                self.b4_hr[self.c4_hr as usize] = dualmono_sample_r + self.g4_hr * reg4n;
                self.b4_lr[self.c4_lr as usize] = dualmono_sample_r + self.g4_lr * reg4n;
                self.b4_pr[self.c4_pr as usize] = dualmono_sample_r + self.g4_pr * reg4n;
                self.c4_dr += 1;
                if self.c4_dr < 0 || self.c4_dr > D4_D {
                    self.c4_dr = 0;
                }
                self.c4_hr += 1;
                if self.c4_hr < 0 || self.c4_hr > D4_H {
                    self.c4_hr = 0;
                }
                self.c4_lr += 1;
                if self.c4_lr < 0 || self.c4_lr > D4_L {
                    self.c4_lr = 0;
                }
                self.c4_pr += 1;
                if self.c4_pr < 0 || self.c4_pr > D4_P {
                    self.c4_pr = 0;
                }
                h_a = self.a4_dr
                    [(self.c4_dr - (if self.c4_dr > D4_D { D4_D + 1 } else { 0 })) as usize];
                h_b = self.a4_hr
                    [(self.c4_hr - (if self.c4_hr > D4_H { D4_H + 1 } else { 0 })) as usize];
                h_c = self.a4_lr
                    [(self.c4_lr - (if self.c4_lr > D4_L { D4_L + 1 } else { 0 })) as usize];
                h_d = self.a4_pr
                    [(self.c4_pr - (if self.c4_pr > D4_P { D4_P + 1 } else { 0 })) as usize];
                self.a4_cr[self.c4_cr as usize] = h_a - (h_b + h_c + h_d);
                self.a4_gr[self.c4_gr as usize] = h_b - (h_a + h_c + h_d);
                self.a4_kr[self.c4_kr as usize] = h_c - (h_a + h_b + h_d);
                self.a4_or[self.c4_or as usize] = h_d - (h_a + h_b + h_c);
                h_a = self.b4_dr
                    [(self.c4_dr - (if self.c4_dr > D4_D { D4_D + 1 } else { 0 })) as usize];
                h_b = self.b4_hr
                    [(self.c4_hr - (if self.c4_hr > D4_H { D4_H + 1 } else { 0 })) as usize];
                h_c = self.b4_lr
                    [(self.c4_lr - (if self.c4_lr > D4_L { D4_L + 1 } else { 0 })) as usize];
                h_d = self.b4_pr
                    [(self.c4_pr - (if self.c4_pr > D4_P { D4_P + 1 } else { 0 })) as usize];
                self.b4_cr[self.c4_cr as usize] = h_a - (h_b + h_c + h_d);
                self.b4_gr[self.c4_gr as usize] = h_b - (h_a + h_c + h_d);
                self.b4_kr[self.c4_kr as usize] = h_c - (h_a + h_b + h_d);
                self.b4_or[self.c4_or as usize] = h_d - (h_a + h_b + h_c);
                self.c4_cr += 1;
                if self.c4_cr < 0 || self.c4_cr > D4_C {
                    self.c4_cr = 0;
                }
                self.c4_gr += 1;
                if self.c4_gr < 0 || self.c4_gr > D4_G {
                    self.c4_gr = 0;
                }
                self.c4_kr += 1;
                if self.c4_kr < 0 || self.c4_kr > D4_K {
                    self.c4_kr = 0;
                }
                self.c4_or += 1;
                if self.c4_or < 0 || self.c4_or > D4_O {
                    self.c4_or = 0;
                }
                h_a = self.a4_cr
                    [(self.c4_cr - (if self.c4_cr > D4_C { D4_C + 1 } else { 0 })) as usize];
                h_b = self.a4_gr
                    [(self.c4_gr - (if self.c4_gr > D4_G { D4_G + 1 } else { 0 })) as usize];
                h_c = self.a4_kr
                    [(self.c4_kr - (if self.c4_kr > D4_K { D4_K + 1 } else { 0 })) as usize];
                h_d = self.a4_or
                    [(self.c4_or - (if self.c4_or > D4_O { D4_O + 1 } else { 0 })) as usize];
                self.a4_br[self.c4_br as usize] = h_a - (h_b + h_c + h_d);
                self.a4_fr[self.c4_fr as usize] = h_b - (h_a + h_c + h_d);
                self.a4_jr[self.c4_jr as usize] = h_c - (h_a + h_b + h_d);
                self.a4_nr[self.c4_nr as usize] = h_d - (h_a + h_b + h_c);
                h_a = self.b4_cr
                    [(self.c4_cr - (if self.c4_cr > D4_C { D4_C + 1 } else { 0 })) as usize];
                h_b = self.b4_gr
                    [(self.c4_gr - (if self.c4_gr > D4_G { D4_G + 1 } else { 0 })) as usize];
                h_c = self.b4_kr
                    [(self.c4_kr - (if self.c4_kr > D4_K { D4_K + 1 } else { 0 })) as usize];
                h_d = self.b4_or
                    [(self.c4_or - (if self.c4_or > D4_O { D4_O + 1 } else { 0 })) as usize];
                self.b4_br[self.c4_br as usize] = h_a - (h_b + h_c + h_d);
                self.b4_fr[self.c4_fr as usize] = h_b - (h_a + h_c + h_d);
                self.b4_jr[self.c4_jr as usize] = h_c - (h_a + h_b + h_d);
                self.b4_nr[self.c4_nr as usize] = h_d - (h_a + h_b + h_c);
                self.c4_br += 1;
                if self.c4_br < 0 || self.c4_br > D4_B {
                    self.c4_br = 0;
                }
                self.c4_fr += 1;
                if self.c4_fr < 0 || self.c4_fr > D4_F {
                    self.c4_fr = 0;
                }
                self.c4_jr += 1;
                if self.c4_jr < 0 || self.c4_jr > D4_J {
                    self.c4_jr = 0;
                }
                self.c4_nr += 1;
                if self.c4_nr < 0 || self.c4_nr > D4_N {
                    self.c4_nr = 0;
                }
                h_a = self.a4_br
                    [(self.c4_br - (if self.c4_br > D4_B { D4_B + 1 } else { 0 })) as usize];
                h_b = self.a4_fr
                    [(self.c4_fr - (if self.c4_fr > D4_F { D4_F + 1 } else { 0 })) as usize];
                h_c = self.a4_jr
                    [(self.c4_jr - (if self.c4_jr > D4_J { D4_J + 1 } else { 0 })) as usize];
                h_d = self.a4_nr
                    [(self.c4_nr - (if self.c4_nr > D4_N { D4_N + 1 } else { 0 })) as usize];
                self.a4_ar[self.c4_ar as usize] = h_a - (h_b + h_c + h_d);
                self.a4_er[self.c4_er as usize] = h_b - (h_a + h_c + h_d);
                self.a4_ir[self.c4_ir as usize] = h_c - (h_a + h_b + h_d);
                self.a4_mr[self.c4_mr as usize] = h_d - (h_a + h_b + h_c);
                h_a = self.b4_br
                    [(self.c4_br - (if self.c4_br > D4_B { D4_B + 1 } else { 0 })) as usize];
                h_b = self.b4_fr
                    [(self.c4_fr - (if self.c4_fr > D4_F { D4_F + 1 } else { 0 })) as usize];
                h_c = self.b4_jr
                    [(self.c4_jr - (if self.c4_jr > D4_J { D4_J + 1 } else { 0 })) as usize];
                h_d = self.b4_nr
                    [(self.c4_nr - (if self.c4_nr > D4_N { D4_N + 1 } else { 0 })) as usize];
                self.b4_ar[self.c4_ar as usize] = h_a - (h_b + h_c + h_d);
                self.b4_er[self.c4_er as usize] = h_b - (h_a + h_c + h_d);
                self.b4_ir[self.c4_ir as usize] = h_c - (h_a + h_b + h_d);
                self.b4_mr[self.c4_mr as usize] = h_d - (h_a + h_b + h_c);
                self.c4_ar += 1;
                if self.c4_ar < 0 || self.c4_ar > D4_A {
                    self.c4_ar = 0;
                }
                self.c4_er += 1;
                if self.c4_er < 0 || self.c4_er > D4_E {
                    self.c4_er = 0;
                }
                self.c4_ir += 1;
                if self.c4_ir < 0 || self.c4_ir > D4_I {
                    self.c4_ir = 0;
                }
                self.c4_mr += 1;
                if self.c4_mr < 0 || self.c4_mr > D4_M {
                    self.c4_mr = 0;
                }
                h_a = self.a4_ar
                    [(self.c4_ar - (if self.c4_ar > D4_A { D4_A + 1 } else { 0 })) as usize];
                h_b = self.a4_er
                    [(self.c4_er - (if self.c4_er > D4_E { D4_E + 1 } else { 0 })) as usize];
                h_c = self.a4_ir
                    [(self.c4_ir - (if self.c4_ir > D4_I { D4_I + 1 } else { 0 })) as usize];
                h_d = self.a4_mr
                    [(self.c4_mr - (if self.c4_mr > D4_M { D4_M + 1 } else { 0 })) as usize];
                self.f4_dr = h_a - (h_b + h_c + h_d);
                self.f4_hr = h_b - (h_a + h_c + h_d);
                self.f4_lr = h_c - (h_a + h_b + h_d);
                self.f4_pr = h_d - (h_a + h_b + h_c);
                main_sample_r = (h_a + h_b + h_c + h_d) * 0.125;
                h_a = self.b4_ar
                    [(self.c4_ar - (if self.c4_ar > D4_A { D4_A + 1 } else { 0 })) as usize];
                h_b = self.b4_er
                    [(self.c4_er - (if self.c4_er > D4_E { D4_E + 1 } else { 0 })) as usize];
                h_c = self.b4_ir
                    [(self.c4_ir - (if self.c4_ir > D4_I { D4_I + 1 } else { 0 })) as usize];
                h_d = self.b4_mr
                    [(self.c4_mr - (if self.c4_mr > D4_M { D4_M + 1 } else { 0 })) as usize];
                self.g4_dr = h_a - (h_b + h_c + h_d);
                self.g4_hr = h_b - (h_a + h_c + h_d);
                self.g4_lr = h_c - (h_a + h_b + h_d);
                self.g4_pr = h_d - (h_a + h_b + h_c);
                dualmono_sample_r = (h_a + h_b + h_c + h_d) * 0.125;
                if wider < 1.0 {
                    input_sample_l = dualmono_sample_r * wider + main_sample_l * (1.0 - wider);
                    input_sample_r = dualmono_sample_l * wider + main_sample_r * (1.0 - wider);
                } else {
                    input_sample_l =
                        dualmono_sample_r * (2.0 - wider) + main_sample_l * (wider - 1.0);
                    input_sample_r =
                        dualmono_sample_l * (2.0 - wider) + -main_sample_r * (wider - 1.0);
                }
                self.bez[BEZ_CL] = self.bez[BEZ_BL];
                self.bez[BEZ_BL] = self.bez[BEZ_AL];
                self.bez[BEZ_AL] = input_sample_l;
                self.bez[BEZ_SAMP_L] = 0.0;
                self.bez[BEZ_CR] = self.bez[BEZ_BR];
                self.bez[BEZ_BR] = self.bez[BEZ_AR];
                self.bez[BEZ_AR] = input_sample_r;
                self.bez[BEZ_SAMP_R] = 0.0;
            }
            let mut x_: f64 = self.bez[BEZ_CYCLE] * bez_trim;
            let cbl: f64 = self.bez[BEZ_CL] * (1.0 - x_) + self.bez[BEZ_BL] * x_;
            let cbr: f64 = self.bez[BEZ_CR] * (1.0 - x_) + self.bez[BEZ_BR] * x_;
            let bal: f64 = self.bez[BEZ_BL] * (1.0 - x_) + self.bez[BEZ_AL] * x_;
            let bar: f64 = self.bez[BEZ_BR] * (1.0 - x_) + self.bez[BEZ_AR] * x_;
            input_sample_l = (self.bez[BEZ_BL] + cbl * (1.0 - x_) + bal * x_) * -0.25;
            input_sample_r = (self.bez[BEZ_BR] + cbr * (1.0 - x_) + bar * x_) * -0.25;
            self.bez_f[BEZ_CYCLE] += derez_freq;
            self.bez_f[BEZ_SAMP_L] += input_sample_l * derez_freq;
            self.bez_f[BEZ_SAMP_R] += input_sample_r * derez_freq;
            if self.bez_f[BEZ_CYCLE] > 1.0 {
                self.bez_f[BEZ_CYCLE] = 0.0;
                self.bez_f[BEZ_CL] = self.bez_f[BEZ_BL];
                self.bez_f[BEZ_BL] = self.bez_f[BEZ_AL];
                self.bez_f[BEZ_AL] = self.bez_f[BEZ_SAMP_L];
                self.bez_f[BEZ_SAMP_L] = 0.0;
                self.bez_f[BEZ_CR] = self.bez_f[BEZ_BR];
                self.bez_f[BEZ_BR] = self.bez_f[BEZ_AR];
                self.bez_f[BEZ_AR] = self.bez_f[BEZ_SAMP_R];
                self.bez_f[BEZ_SAMP_R] = 0.0;
            }
            x_ = self.bez_f[BEZ_CYCLE] * bez_freq_trim;
            let cb_lfreq: f64 = self.bez_f[BEZ_CL] * (1.0 - x_) + self.bez_f[BEZ_BL] * x_;
            let ba_lfreq: f64 = self.bez_f[BEZ_BL] * (1.0 - x_) + self.bez_f[BEZ_AL] * x_;
            input_sample_l = (self.bez_f[BEZ_BL] + cb_lfreq * (1.0 - x_) + ba_lfreq * x_) * 0.5;
            let cb_rfreq: f64 = self.bez_f[BEZ_CR] * (1.0 - x_) + self.bez_f[BEZ_BR] * x_;
            let ba_rfreq: f64 = self.bez_f[BEZ_BR] * (1.0 - x_) + self.bez_f[BEZ_AR] * x_;
            input_sample_r = (self.bez_f[BEZ_BR] + cb_rfreq * (1.0 - x_) + ba_rfreq * x_) * 0.5;
            input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
            input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            let mut expon: i32;
            expon = crate::noise::exponent(f64::from(input_sample_l as f32));
            crate::noise::xorshift(&mut self.noise.left);
            input_sample_l += (f64::from(self.noise.left) - 2147483647.0)
                * 5.5e-36
                * f64::powf(2.0, f64::from(expon + 62));
            expon = crate::noise::exponent(f64::from(input_sample_r as f32));
            crate::noise::xorshift(&mut self.noise.right);
            input_sample_r += (f64::from(self.noise.right) - 2147483647.0)
                * 5.5e-36
                * f64::powf(2.0, f64::from(expon + 62));
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
