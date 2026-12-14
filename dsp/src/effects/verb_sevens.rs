//! VerbSevens · Airwindows (MIT)
use crate::reverb::matrix::{LateMatrix, Topology};
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("VerbSevens", "rsvsev", &[]);

const BEZ_AL: usize = 0;
const BEZ_AR: usize = 1;
const BEZ_BL: usize = 2;
const BEZ_BR: usize = 3;
const BEZ_CL: usize = 4;
const BEZ_CR: usize = 5;
const BEZ_SAMP_L: usize = 10;
const BEZ_SAMP_R: usize = 11;
const BEZ_CYCLE: usize = 12;
const D4_A: i32 = 17;
const D4_B: i32 = 19;
const D4_C: i32 = 24;
const D4_D: i32 = 6682;
const D4_E: i32 = 31;
const D4_F: i32 = 37;
const D4_G: i32 = 41;
const D4_H: i32 = 43;
const D4_I: i32 = 47;
const D4_J: i32 = 6312;
const D4_K: i32 = 755;
const D4_L: i32 = 6697;
const D4_M: i32 = 67;
const D4_N: i32 = 71;
const D4_O: i32 = 73;
const D4_P: i32 = 6638;
const LATE_DELAYS: [[usize; 6]; 6] = [
    [511, 1282, 772, 2663, 227, 763],
    [626, 265, 3699, 3489, 2923, 281],
    [592, 2551, 136, 2795, 2000, 1652],
    [394, 535, 2114, 69, 1239, 2822],
    [269, 508, 2962, 2959, 214, 189],
    [1120, 226, 530, 847, 539, 1989],
];
#[derive(Debug)]
struct State {
    a4_al: [f64; 22],
    a4_bl: [f64; 24],
    a4_cl: [f64; 29],
    a4_dl: Box<[f64]>,
    a4_el: [f64; 36],
    a4_fl: [f64; 42],
    a4_gl: [f64; 46],
    a4_hl: [f64; 48],
    a4_il: [f64; 52],
    a4_jl: Box<[f64]>,
    a4_kl: Box<[f64]>,
    a4_ll: Box<[f64]>,
    a4_ml: [f64; 72],
    a4_nl: [f64; 76],
    a4_ol: [f64; 78],
    a4_pl: Box<[f64]>,
    a4_ar: [f64; 22],
    a4_br: [f64; 24],
    a4_cr: [f64; 29],
    a4_dr: Box<[f64]>,
    a4_er: [f64; 36],
    a4_fr: [f64; 42],
    a4_gr: [f64; 46],
    a4_hr: [f64; 48],
    a4_ir: [f64; 52],
    a4_jr: Box<[f64]>,
    a4_kr: Box<[f64]>,
    a4_lr: Box<[f64]>,
    a4_mr: [f64; 72],
    a4_nr: [f64; 76],
    a4_or: [f64; 78],
    a4_pr: Box<[f64]>,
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
    late: LateMatrix,
    h_al: f64,
    h_bl: f64,
    h_cl: f64,
    h_dl: f64,
    h_el: f64,
    h_ar: f64,
    h_br: f64,
    h_cr: f64,
    h_dr: f64,
    h_er: f64,
    bez: [f64; 13],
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
            a4_al: [0.0; 22],
            a4_bl: [0.0; 24],
            a4_cl: [0.0; 29],
            a4_dl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a4_dl), 0.0, 6687),
            a4_el: [0.0; 36],
            a4_fl: [0.0; 42],
            a4_gl: [0.0; 46],
            a4_hl: [0.0; 48],
            a4_il: [0.0; 52],
            a4_jl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a4_jl), 0.0, 6317),
            a4_kl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a4_kl), 0.0, 760),
            a4_ll: crate::buffer(old.as_deref_mut().map(|s| &mut s.a4_ll), 0.0, 6702),
            a4_ml: [0.0; 72],
            a4_nl: [0.0; 76],
            a4_ol: [0.0; 78],
            a4_pl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a4_pl), 0.0, 6643),
            a4_ar: [0.0; 22],
            a4_br: [0.0; 24],
            a4_cr: [0.0; 29],
            a4_dr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a4_dr), 0.0, 6687),
            a4_er: [0.0; 36],
            a4_fr: [0.0; 42],
            a4_gr: [0.0; 46],
            a4_hr: [0.0; 48],
            a4_ir: [0.0; 52],
            a4_jr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a4_jr), 0.0, 6317),
            a4_kr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a4_kr), 0.0, 760),
            a4_lr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a4_lr), 0.0, 6702),
            a4_mr: [0.0; 72],
            a4_nr: [0.0; 76],
            a4_or: [0.0; 78],
            a4_pr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a4_pr), 0.0, 6643),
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
            late: LateMatrix::initialize(LATE_DELAYS, old.map(|s| &mut s.late)),
            h_al: 0.0,
            h_bl: 0.0,
            h_cl: 0.0,
            h_dl: 0.0,
            h_el: 0.0,
            h_ar: 0.0,
            h_br: 0.0,
            h_cr: 0.0,
            h_dr: 0.0,
            h_er: 0.0,
            bez: [0.0; 13],
            noise: crate::noise::Stereo::default(),
        };
        state.bez[BEZ_CYCLE] = 1.0;
        state
    }
}

impl Kernel<0> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let mut overallscale: f64 = 1.0;
        overallscale /= 48000.0;
        overallscale *= sample_rate;
        let mut reg4n: f64 = 0.0625;
        let ga4n: f64 = (reg4n + reg4n + 0.03125) * 0.22;
        reg4n = (reg4n + reg4n + 0.03125) * 0.345;
        let mut reg6n: f64 = 0.0078125;
        let ga6n: f64 = (reg6n + reg6n + 0.00390625) * 0.32;
        reg6n = (reg6n + reg6n + 0.00390625) * 0.34;
        let mut down_rez: f64 = overallscale / (overallscale + 0.99999) / overallscale;
        down_rez = f64::min(f64::max(down_rez, 0.0005), 1.0 / overallscale);
        let bez_fraction: i32 = (1.0 / down_rez) as i32;
        let mut bez_trim: f64 = f64::from(bez_fraction) / (f64::from(bez_fraction) + 1.0);
        down_rez = 0.99999999 / f64::from(bez_fraction);
        bez_trim = 1.0 - down_rez * bez_trim;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            self.bez[BEZ_CYCLE] += down_rez;
            self.bez[BEZ_SAMP_L] += input_sample_l * down_rez;
            self.bez[BEZ_SAMP_R] += input_sample_r * down_rez;
            if self.bez[BEZ_CYCLE] > bez_trim {
                self.bez[BEZ_CYCLE] = 0.0;
                input_sample_l = self.bez[BEZ_SAMP_L];
                input_sample_r = self.bez[BEZ_SAMP_R];
                self.a4_al[self.c4_al as usize] = self.f4_al * reg4n + input_sample_l;
                self.a4_bl[self.c4_bl as usize] = self.f4_bl * reg4n + input_sample_l;
                self.a4_cl[self.c4_cl as usize] = self.f4_cl * reg4n + input_sample_l;
                self.a4_dl[self.c4_dl as usize] = self.f4_dl * reg4n + input_sample_l;
                self.a4_dr[self.c4_dr as usize] = self.f4_dr * reg4n + input_sample_r;
                self.a4_hr[self.c4_hr as usize] = self.f4_hr * reg4n + input_sample_r;
                self.a4_lr[self.c4_lr as usize] = self.f4_lr * reg4n + input_sample_r;
                self.a4_pr[self.c4_pr as usize] = self.f4_pr * reg4n + input_sample_r;
                self.c4_al += 1;
                self.c4_bl += 1;
                self.c4_cl += 1;
                self.c4_dl += 1;
                self.c4_dr += 1;
                self.c4_hr += 1;
                self.c4_lr += 1;
                self.c4_pr += 1;
                if self.c4_al > D4_A {
                    self.c4_al = 0;
                }
                if self.c4_bl > D4_B {
                    self.c4_bl = 0;
                }
                if self.c4_cl > D4_C {
                    self.c4_cl = 0;
                }
                if self.c4_dl > D4_D {
                    self.c4_dl = 0;
                }
                if self.c4_dr > D4_D {
                    self.c4_dr = 0;
                }
                if self.c4_hr > D4_H {
                    self.c4_hr = 0;
                }
                if self.c4_lr > D4_L {
                    self.c4_lr = 0;
                }
                if self.c4_pr > D4_P {
                    self.c4_pr = 0;
                }
                self.h_al = self.a4_al[self.c4_al as usize];
                self.h_bl = self.a4_bl[self.c4_bl as usize];
                self.h_cl = self.a4_cl[self.c4_cl as usize];
                self.h_dl = self.a4_dl[self.c4_dl as usize];
                self.h_ar = self.a4_dr[self.c4_dr as usize];
                self.h_br = self.a4_hr[self.c4_hr as usize];
                self.h_cr = self.a4_lr[self.c4_lr as usize];
                self.h_dr = self.a4_pr[self.c4_pr as usize];
                self.h_el = -(self.h_al + self.h_bl + self.h_cl + self.h_dl);
                self.h_er = -(self.h_ar + self.h_br + self.h_cr + self.h_dr);
                self.a4_el[self.c4_el as usize] = self.h_al * f64::from(2.0f32) + self.h_el;
                self.a4_fl[self.c4_fl as usize] = self.h_bl * f64::from(2.0f32) + self.h_el;
                self.a4_gl[self.c4_gl as usize] = self.h_cl * f64::from(2.0f32) + self.h_el;
                self.a4_hl[self.c4_hl as usize] = self.h_dl * f64::from(2.0f32) + self.h_el;
                self.a4_cr[self.c4_cr as usize] = self.h_ar * f64::from(2.0f32) + self.h_er;
                self.a4_gr[self.c4_gr as usize] = self.h_br * f64::from(2.0f32) + self.h_er;
                self.a4_kr[self.c4_kr as usize] = self.h_cr * f64::from(2.0f32) + self.h_er;
                self.a4_or[self.c4_or as usize] = self.h_dr * f64::from(2.0f32) + self.h_er;
                self.c4_el += 1;
                self.c4_fl += 1;
                self.c4_gl += 1;
                self.c4_hl += 1;
                self.c4_cr += 1;
                self.c4_gr += 1;
                self.c4_kr += 1;
                self.c4_or += 1;
                if self.c4_el > D4_E {
                    self.c4_el = 0;
                }
                if self.c4_fl > D4_F {
                    self.c4_fl = 0;
                }
                if self.c4_gl > D4_G {
                    self.c4_gl = 0;
                }
                if self.c4_hl > D4_H {
                    self.c4_hl = 0;
                }
                if self.c4_cr > D4_C {
                    self.c4_cr = 0;
                }
                if self.c4_gr > D4_G {
                    self.c4_gr = 0;
                }
                if self.c4_kr > D4_K {
                    self.c4_kr = 0;
                }
                if self.c4_or > D4_O {
                    self.c4_or = 0;
                }
                self.h_al = self.a4_el[self.c4_el as usize];
                self.h_bl = self.a4_fl[self.c4_fl as usize];
                self.h_cl = self.a4_gl[self.c4_gl as usize];
                self.h_dl = self.a4_hl[self.c4_hl as usize];
                self.h_ar = self.a4_cr[self.c4_cr as usize];
                self.h_br = self.a4_gr[self.c4_gr as usize];
                self.h_cr = self.a4_kr[self.c4_kr as usize];
                self.h_dr = self.a4_or[self.c4_or as usize];
                self.h_el = -(self.h_al + self.h_bl + self.h_cl + self.h_dl);
                self.h_er = -(self.h_ar + self.h_br + self.h_cr + self.h_dr);
                self.a4_il[self.c4_il as usize] = self.h_al * f64::from(2.0f32) + self.h_el;
                self.a4_jl[self.c4_jl as usize] = self.h_bl * f64::from(2.0f32) + self.h_el;
                self.a4_kl[self.c4_kl as usize] = self.h_cl * f64::from(2.0f32) + self.h_el;
                self.a4_ll[self.c4_ll as usize] = self.h_dl * f64::from(2.0f32) + self.h_el;
                self.a4_br[self.c4_br as usize] = self.h_ar * f64::from(2.0f32) + self.h_er;
                self.a4_fr[self.c4_fr as usize] = self.h_br * f64::from(2.0f32) + self.h_er;
                self.a4_jr[self.c4_jr as usize] = self.h_cr * f64::from(2.0f32) + self.h_er;
                self.a4_nr[self.c4_nr as usize] = self.h_dr * f64::from(2.0f32) + self.h_er;
                self.c4_il += 1;
                self.c4_jl += 1;
                self.c4_kl += 1;
                self.c4_ll += 1;
                self.c4_br += 1;
                self.c4_fr += 1;
                self.c4_jr += 1;
                self.c4_nr += 1;
                if self.c4_il > D4_I {
                    self.c4_il = 0;
                }
                if self.c4_jl > D4_J {
                    self.c4_jl = 0;
                }
                if self.c4_kl > D4_K {
                    self.c4_kl = 0;
                }
                if self.c4_ll > D4_L {
                    self.c4_ll = 0;
                }
                if self.c4_br > D4_B {
                    self.c4_br = 0;
                }
                if self.c4_fr > D4_F {
                    self.c4_fr = 0;
                }
                if self.c4_jr > D4_J {
                    self.c4_jr = 0;
                }
                if self.c4_nr > D4_N {
                    self.c4_nr = 0;
                }
                self.h_al = self.a4_il[self.c4_il as usize];
                self.h_bl = self.a4_jl[self.c4_jl as usize];
                self.h_cl = self.a4_kl[self.c4_kl as usize];
                self.h_dl = self.a4_ll[self.c4_ll as usize];
                self.h_ar = self.a4_br[self.c4_br as usize];
                self.h_br = self.a4_fr[self.c4_fr as usize];
                self.h_cr = self.a4_jr[self.c4_jr as usize];
                self.h_dr = self.a4_nr[self.c4_nr as usize];
                self.h_el = -(self.h_al + self.h_bl + self.h_cl + self.h_dl);
                self.h_er = -(self.h_ar + self.h_br + self.h_cr + self.h_dr);
                self.a4_ml[self.c4_ml as usize] = self.h_al * f64::from(2.0f32) + self.h_el;
                self.a4_nl[self.c4_nl as usize] = self.h_bl * f64::from(2.0f32) + self.h_el;
                self.a4_ol[self.c4_ol as usize] = self.h_cl * f64::from(2.0f32) + self.h_el;
                self.a4_pl[self.c4_pl as usize] = self.h_dl * f64::from(2.0f32) + self.h_el;
                self.a4_ar[self.c4_ar as usize] = self.h_ar * f64::from(2.0f32) + self.h_er;
                self.a4_er[self.c4_er as usize] = self.h_br * f64::from(2.0f32) + self.h_er;
                self.a4_ir[self.c4_ir as usize] = self.h_cr * f64::from(2.0f32) + self.h_er;
                self.a4_mr[self.c4_mr as usize] = self.h_dr * f64::from(2.0f32) + self.h_er;
                self.c4_ml += 1;
                self.c4_nl += 1;
                self.c4_ol += 1;
                self.c4_pl += 1;
                self.c4_ar += 1;
                self.c4_er += 1;
                self.c4_ir += 1;
                self.c4_mr += 1;
                if self.c4_ml > D4_M {
                    self.c4_ml = 0;
                }
                if self.c4_nl > D4_N {
                    self.c4_nl = 0;
                }
                if self.c4_ol > D4_O {
                    self.c4_ol = 0;
                }
                if self.c4_pl > D4_P {
                    self.c4_pl = 0;
                }
                if self.c4_ar > D4_A {
                    self.c4_ar = 0;
                }
                if self.c4_er > D4_E {
                    self.c4_er = 0;
                }
                if self.c4_ir > D4_I {
                    self.c4_ir = 0;
                }
                if self.c4_mr > D4_M {
                    self.c4_mr = 0;
                }
                self.h_al = self.a4_ml[self.c4_ml as usize];
                self.h_bl = self.a4_nl[self.c4_nl as usize];
                self.h_cl = self.a4_ol[self.c4_ol as usize];
                self.h_dl = self.a4_pl[self.c4_pl as usize];
                self.h_ar = self.a4_ar[self.c4_ar as usize];
                self.h_br = self.a4_er[self.c4_er as usize];
                self.h_cr = self.a4_ir[self.c4_ir as usize];
                self.h_dr = self.a4_mr[self.c4_mr as usize];
                self.h_el = -(self.h_al + self.h_bl + self.h_cl + self.h_dl);
                self.h_er = -(self.h_ar + self.h_br + self.h_cr + self.h_dr);
                self.f4_al = self.h_ar * f64::from(2.0f32) + self.h_er;
                self.f4_bl = self.h_br * f64::from(2.0f32) + self.h_er;
                self.f4_cl = self.h_cr * f64::from(2.0f32) + self.h_er;
                self.f4_dl = self.h_dr * f64::from(2.0f32) + self.h_er;
                self.f4_dr = self.h_al * f64::from(2.0f32) + self.h_el;
                self.f4_hr = self.h_bl * f64::from(2.0f32) + self.h_el;
                self.f4_lr = self.h_cl * f64::from(2.0f32) + self.h_el;
                self.f4_pr = self.h_dl * f64::from(2.0f32) + self.h_el;
                input_sample_l = (self.h_al + self.h_bl + self.h_cl + self.h_dl) * ga4n;
                input_sample_r = (self.h_ar + self.h_br + self.h_cr + self.h_dr) * ga4n;
                [input_sample_l, input_sample_r] = self.late.process(
                    [input_sample_l, input_sample_r],
                    reg6n,
                    ga6n,
                    Topology::Conference,
                );
                self.bez[BEZ_CL] = self.bez[BEZ_BL];
                self.bez[BEZ_BL] = self.bez[BEZ_AL];
                self.bez[BEZ_AL] = input_sample_l;
                self.bez[BEZ_SAMP_L] = 0.0;
                self.bez[BEZ_CR] = self.bez[BEZ_BR];
                self.bez[BEZ_BR] = self.bez[BEZ_AR];
                self.bez[BEZ_AR] = input_sample_r;
                self.bez[BEZ_SAMP_R] = 0.0;
            }
            let x_: f64 = self.bez[BEZ_CYCLE];
            input_sample_l = (self.bez[BEZ_BL]
                + self.bez[BEZ_CL] * (1.0 - x_) * (1.0 - x_)
                + self.bez[BEZ_BL] * 2.0 * (1.0 - x_) * x_
                + self.bez[BEZ_AL] * x_ * x_)
                * -0.375;
            input_sample_r = (self.bez[BEZ_BR]
                + self.bez[BEZ_CR] * (1.0 - x_) * (1.0 - x_)
                + self.bez[BEZ_BR] * 2.0 * (1.0 - x_) * x_
                + self.bez[BEZ_AR] * x_ * x_)
                * -0.375;
            [*left_sample, *right_sample] = self
                .noise
                .output_decorrelated([input_sample_l, input_sample_r], precision);
        }
    }
}
