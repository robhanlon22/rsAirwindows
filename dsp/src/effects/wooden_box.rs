//! WoodenBox · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "WoodenBox",
    "rswdbx",
    &[
        Parameter::new("Select", 0.5).curve(|x| (x * 16.999).trunc()),
        Parameter::new("Reso", 0.5),
        Parameter::new("Depth", 0.5),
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
const D4_A: i32 = 173;
const D4_B: i32 = 82;
const D4_C: i32 = 240;
const D4_D: i32 = 191;
const D4_E: i32 = 196;
const D4_F: i32 = 257;
const D4_G: i32 = 203;
const D4_H: i32 = 252;
const D4_I: i32 = 207;
const D4_J: i32 = 203;
const D4_K: i32 = 250;
const D4_L: i32 = 220;
const D4_M: i32 = 261;
const D4_N: i32 = 235;
const D4_O: i32 = 161;
const D4_P: i32 = 161;
#[derive(Debug)]
struct State {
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
    b4_al: Box<[f64]>,
    b4_bl: [f64; 87],
    b4_cl: Box<[f64]>,
    b4_dl: Box<[f64]>,
    b4_el: Box<[f64]>,
    b4_fl: Box<[f64]>,
    b4_gl: Box<[f64]>,
    b4_hl: Box<[f64]>,
    b4_il: Box<[f64]>,
    b4_jl: Box<[f64]>,
    b4_kl: Box<[f64]>,
    b4_ll: Box<[f64]>,
    b4_ml: Box<[f64]>,
    b4_nl: Box<[f64]>,
    b4_ol: Box<[f64]>,
    b4_pl: Box<[f64]>,
    b4_ar: Box<[f64]>,
    b4_br: [f64; 87],
    b4_cr: Box<[f64]>,
    b4_dr: Box<[f64]>,
    b4_er: Box<[f64]>,
    b4_fr: Box<[f64]>,
    b4_gr: Box<[f64]>,
    b4_hr: Box<[f64]>,
    b4_ir: Box<[f64]>,
    b4_jr: Box<[f64]>,
    b4_kr: Box<[f64]>,
    b4_lr: Box<[f64]>,
    b4_mr: Box<[f64]>,
    b4_nr: Box<[f64]>,
    b4_or: Box<[f64]>,
    b4_pr: Box<[f64]>,
    g4_al: f64,
    g4_bl: f64,
    g4_cl: f64,
    g4_dl: f64,
    g4_dr: f64,
    g4_hr: f64,
    g4_lr: f64,
    g4_pr: f64,
    bez: [f64; 9],
    short_a: i32,
    short_b: i32,
    short_c: i32,
    short_d: i32,
    short_e: i32,
    short_f: i32,
    short_g: i32,
    short_h: i32,
    short_i: i32,
    short_j: i32,
    short_k: i32,
    short_l: i32,
    short_m: i32,
    short_n: i32,
    short_o: i32,
    short_p: i32,
    prevclearcoat: i32,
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
            b4_al: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_al), 0.0, 178),
            b4_bl: [0.0; 87],
            b4_cl: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_cl), 0.0, 245),
            b4_dl: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_dl), 0.0, 196),
            b4_el: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_el), 0.0, 201),
            b4_fl: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_fl), 0.0, 262),
            b4_gl: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_gl), 0.0, 208),
            b4_hl: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_hl), 0.0, 257),
            b4_il: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_il), 0.0, 212),
            b4_jl: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_jl), 0.0, 208),
            b4_kl: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_kl), 0.0, 255),
            b4_ll: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_ll), 0.0, 225),
            b4_ml: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_ml), 0.0, 266),
            b4_nl: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_nl), 0.0, 240),
            b4_ol: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_ol), 0.0, 166),
            b4_pl: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_pl), 0.0, 166),
            b4_ar: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_ar), 0.0, 178),
            b4_br: [0.0; 87],
            b4_cr: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_cr), 0.0, 245),
            b4_dr: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_dr), 0.0, 196),
            b4_er: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_er), 0.0, 201),
            b4_fr: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_fr), 0.0, 262),
            b4_gr: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_gr), 0.0, 208),
            b4_hr: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_hr), 0.0, 257),
            b4_ir: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_ir), 0.0, 212),
            b4_jr: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_jr), 0.0, 208),
            b4_kr: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_kr), 0.0, 255),
            b4_lr: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_lr), 0.0, 225),
            b4_mr: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_mr), 0.0, 266),
            b4_nr: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_nr), 0.0, 240),
            b4_or: crate::buffer(old.as_deref_mut().map(|s| &mut s.b4_or), 0.0, 166),
            b4_pr: crate::buffer(old.map(|s| &mut s.b4_pr), 0.0, 166),
            g4_al: 0.0,
            g4_bl: 0.0,
            g4_cl: 0.0,
            g4_dl: 0.0,
            g4_dr: 0.0,
            g4_hr: 0.0,
            g4_lr: 0.0,
            g4_pr: 0.0,
            bez: [0.0; 9],
            short_a: 173,
            short_b: 82,
            short_c: 240,
            short_d: 191,
            short_e: 196,
            short_f: 257,
            short_g: 203,
            short_h: 252,
            short_i: 207,
            short_j: 203,
            short_k: 250,
            short_l: 220,
            short_m: 261,
            short_n: 235,
            short_o: 161,
            short_p: 161,
            prevclearcoat: -1,
            noise: crate::noise::Stereo::default(),
        };
        state.bez[BEZ_CYCLE] = 1.0;
        state
    }
}

impl Kernel<3> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_select, control_reso, control_depth] = params;
        let overallscale = crate::math::scale(sample_rate);
        let clearcoat: i32 = (f64::from(control_select) * 16.999) as i32;
        if clearcoat != self.prevclearcoat {
            {
                let mut count: i32 = 0;
                while count < D4_A + 2 {
                    self.b4_al[count as usize] = 0.0;
                    self.b4_ar[count as usize] = 0.0;
                    count += 1;
                }
            }
            {
                let mut count: i32 = 0;
                while count < D4_B + 2 {
                    self.b4_bl[count as usize] = 0.0;
                    self.b4_br[count as usize] = 0.0;
                    count += 1;
                }
            }
            {
                let mut count: i32 = 0;
                while count < D4_C + 2 {
                    self.b4_cl[count as usize] = 0.0;
                    self.b4_cr[count as usize] = 0.0;
                    count += 1;
                }
            }
            {
                let mut count: i32 = 0;
                while count < D4_D + 2 {
                    self.b4_dl[count as usize] = 0.0;
                    self.b4_dr[count as usize] = 0.0;
                    count += 1;
                }
            }
            {
                let mut count: i32 = 0;
                while count < D4_E + 2 {
                    self.b4_el[count as usize] = 0.0;
                    self.b4_er[count as usize] = 0.0;
                    count += 1;
                }
            }
            {
                let mut count: i32 = 0;
                while count < D4_F + 2 {
                    self.b4_fl[count as usize] = 0.0;
                    self.b4_fr[count as usize] = 0.0;
                    count += 1;
                }
            }
            {
                let mut count: i32 = 0;
                while count < D4_G + 2 {
                    self.b4_gl[count as usize] = 0.0;
                    self.b4_gr[count as usize] = 0.0;
                    count += 1;
                }
            }
            {
                let mut count: i32 = 0;
                while count < D4_H + 2 {
                    self.b4_hl[count as usize] = 0.0;
                    self.b4_hr[count as usize] = 0.0;
                    count += 1;
                }
            }
            {
                let mut count: i32 = 0;
                while count < D4_I + 2 {
                    self.b4_il[count as usize] = 0.0;
                    self.b4_ir[count as usize] = 0.0;
                    count += 1;
                }
            }
            {
                let mut count: i32 = 0;
                while count < D4_J + 2 {
                    self.b4_jl[count as usize] = 0.0;
                    self.b4_jr[count as usize] = 0.0;
                    count += 1;
                }
            }
            {
                let mut count: i32 = 0;
                while count < D4_K + 2 {
                    self.b4_kl[count as usize] = 0.0;
                    self.b4_kr[count as usize] = 0.0;
                    count += 1;
                }
            }
            {
                let mut count: i32 = 0;
                while count < D4_L + 2 {
                    self.b4_ll[count as usize] = 0.0;
                    self.b4_lr[count as usize] = 0.0;
                    count += 1;
                }
            }
            {
                let mut count: i32 = 0;
                while count < D4_M + 2 {
                    self.b4_ml[count as usize] = 0.0;
                    self.b4_mr[count as usize] = 0.0;
                    count += 1;
                }
            }
            {
                let mut count: i32 = 0;
                while count < D4_N + 2 {
                    self.b4_nl[count as usize] = 0.0;
                    self.b4_nr[count as usize] = 0.0;
                    count += 1;
                }
            }
            {
                let mut count: i32 = 0;
                while count < D4_O + 2 {
                    self.b4_ol[count as usize] = 0.0;
                    self.b4_or[count as usize] = 0.0;
                    count += 1;
                }
            }
            {
                let mut count: i32 = 0;
                while count < D4_P + 2 {
                    self.b4_pl[count as usize] = 0.0;
                    self.b4_pr[count as usize] = 0.0;
                    count += 1;
                }
            }
            self.c4_al = 1;
            self.c4_bl = 1;
            self.c4_cl = 1;
            self.c4_dl = 1;
            self.c4_el = 1;
            self.c4_fl = 1;
            self.c4_gl = 1;
            self.c4_hl = 1;
            self.c4_il = 1;
            self.c4_jl = 1;
            self.c4_kl = 1;
            self.c4_ll = 1;
            self.c4_ml = 1;
            self.c4_nl = 1;
            self.c4_ol = 1;
            self.c4_pl = 1;
            self.c4_ar = 1;
            self.c4_br = 1;
            self.c4_cr = 1;
            self.c4_dr = 1;
            self.c4_er = 1;
            self.c4_fr = 1;
            self.c4_gr = 1;
            self.c4_hr = 1;
            self.c4_ir = 1;
            self.c4_jr = 1;
            self.c4_kr = 1;
            self.c4_lr = 1;
            self.c4_mr = 1;
            self.c4_nr = 1;
            self.c4_or = 1;
            self.c4_pr = 1;
            match clearcoat {
                0 => {
                    self.short_a = 17;
                    self.short_b = 10;
                    self.short_c = 23;
                    self.short_d = 3;
                    self.short_e = 8;
                    self.short_f = 7;
                    self.short_g = 41;
                    self.short_h = 6;
                    self.short_i = 3;
                    self.short_j = 6;
                    self.short_k = 59;
                    self.short_l = 61;
                    self.short_m = 4;
                    self.short_n = 71;
                    self.short_o = 5;
                    self.short_p = 4;
                }
                1 => {
                    self.short_a = 12;
                    self.short_b = 19;
                    self.short_c = 89;
                    self.short_d = 25;
                    self.short_e = 92;
                    self.short_f = 8;
                    self.short_g = 41;
                    self.short_h = 11;
                    self.short_i = 80;
                    self.short_j = 27;
                    self.short_k = 6;
                    self.short_l = 4;
                    self.short_m = 3;
                    self.short_n = 21;
                    self.short_o = 7;
                    self.short_p = 63;
                }
                2 => {
                    self.short_a = 35;
                    self.short_b = 19;
                    self.short_c = 5;
                    self.short_d = 7;
                    self.short_e = 15;
                    self.short_f = 7;
                    self.short_g = 41;
                    self.short_h = 191;
                    self.short_i = 177;
                    self.short_j = 3;
                    self.short_k = 6;
                    self.short_l = 22;
                    self.short_m = 23;
                    self.short_n = 118;
                    self.short_o = 4;
                    self.short_p = 79;
                }
                3 => {
                    self.short_a = 17;
                    self.short_b = 19;
                    self.short_c = 105;
                    self.short_d = 135;
                    self.short_e = 31;
                    self.short_f = 86;
                    self.short_g = 41;
                    self.short_h = 16;
                    self.short_i = 3;
                    self.short_j = 16;
                    self.short_k = 6;
                    self.short_l = 151;
                    self.short_m = 147;
                    self.short_n = 26;
                    self.short_o = 3;
                    self.short_p = 10;
                }
                4 => {
                    self.short_a = 134;
                    self.short_b = 13;
                    self.short_c = 26;
                    self.short_d = 10;
                    self.short_e = 34;
                    self.short_f = 24;
                    self.short_g = 4;
                    self.short_h = 60;
                    self.short_i = 88;
                    self.short_j = 9;
                    self.short_k = 155;
                    self.short_l = 11;
                    self.short_m = 3;
                    self.short_n = 18;
                    self.short_o = 9;
                    self.short_p = 161;
                }
                5 => {
                    self.short_a = 17;
                    self.short_b = 82;
                    self.short_c = 23;
                    self.short_d = 29;
                    self.short_e = 133;
                    self.short_f = 3;
                    self.short_g = 41;
                    self.short_h = 27;
                    self.short_i = 10;
                    self.short_j = 177;
                    self.short_k = 6;
                    self.short_l = 37;
                    self.short_m = 14;
                    self.short_n = 145;
                    self.short_o = 4;
                    self.short_p = 9;
                }
                6 => {
                    self.short_a = 31;
                    self.short_b = 19;
                    self.short_c = 3;
                    self.short_d = 29;
                    self.short_e = 196;
                    self.short_f = 11;
                    self.short_g = 10;
                    self.short_h = 65;
                    self.short_i = 21;
                    self.short_j = 3;
                    self.short_k = 148;
                    self.short_l = 4;
                    self.short_m = 26;
                    self.short_n = 7;
                    self.short_o = 161;
                    self.short_p = 155;
                }
                7 => {
                    self.short_a = 17;
                    self.short_b = 8;
                    self.short_c = 3;
                    self.short_d = 37;
                    self.short_e = 3;
                    self.short_f = 19;
                    self.short_g = 41;
                    self.short_h = 15;
                    self.short_i = 7;
                    self.short_j = 197;
                    self.short_k = 178;
                    self.short_l = 22;
                    self.short_m = 26;
                    self.short_n = 97;
                    self.short_o = 16;
                    self.short_p = 156;
                }
                8 => {
                    self.short_a = 17;
                    self.short_b = 3;
                    self.short_c = 8;
                    self.short_d = 29;
                    self.short_e = 39;
                    self.short_f = 156;
                    self.short_g = 7;
                    self.short_h = 43;
                    self.short_i = 101;
                    self.short_j = 8;
                    self.short_k = 15;
                    self.short_l = 169;
                    self.short_m = 67;
                    self.short_n = 39;
                    self.short_o = 154;
                    self.short_p = 4;
                }
                9 => {
                    self.short_a = 18;
                    self.short_b = 19;
                    self.short_c = 23;
                    self.short_d = 5;
                    self.short_e = 176;
                    self.short_f = 3;
                    self.short_g = 41;
                    self.short_h = 147;
                    self.short_i = 7;
                    self.short_j = 148;
                    self.short_k = 5;
                    self.short_l = 15;
                    self.short_m = 10;
                    self.short_n = 30;
                    self.short_o = 119;
                    self.short_p = 19;
                }
                10 => {
                    self.short_a = 173;
                    self.short_b = 19;
                    self.short_c = 23;
                    self.short_d = 27;
                    self.short_e = 8;
                    self.short_f = 37;
                    self.short_g = 7;
                    self.short_h = 202;
                    self.short_i = 8;
                    self.short_j = 13;
                    self.short_k = 3;
                    self.short_l = 174;
                    self.short_m = 67;
                    self.short_n = 21;
                    self.short_o = 73;
                    self.short_p = 14;
                }
                11 => {
                    self.short_a = 17;
                    self.short_b = 19;
                    self.short_c = 23;
                    self.short_d = 25;
                    self.short_e = 19;
                    self.short_f = 145;
                    self.short_g = 9;
                    self.short_h = 43;
                    self.short_i = 47;
                    self.short_j = 203;
                    self.short_k = 18;
                    self.short_l = 180;
                    self.short_m = 226;
                    self.short_n = 3;
                    self.short_o = 73;
                    self.short_p = 12;
                }
                12 => {
                    self.short_a = 17;
                    self.short_b = 19;
                    self.short_c = 23;
                    self.short_d = 3;
                    self.short_e = 3;
                    self.short_f = 20;
                    self.short_g = 203;
                    self.short_h = 99;
                    self.short_i = 207;
                    self.short_j = 15;
                    self.short_k = 10;
                    self.short_l = 61;
                    self.short_m = 20;
                    self.short_n = 174;
                    self.short_o = 33;
                    self.short_p = 77;
                }
                13 => {
                    self.short_a = 17;
                    self.short_b = 19;
                    self.short_c = 23;
                    self.short_d = 29;
                    self.short_e = 3;
                    self.short_f = 210;
                    self.short_g = 183;
                    self.short_h = 43;
                    self.short_i = 13;
                    self.short_j = 12;
                    self.short_k = 26;
                    self.short_l = 220;
                    self.short_m = 67;
                    self.short_n = 235;
                    self.short_o = 11;
                    self.short_p = 23;
                }
                14 => {
                    self.short_a = 17;
                    self.short_b = 3;
                    self.short_c = 21;
                    self.short_d = 191;
                    self.short_e = 31;
                    self.short_f = 10;
                    self.short_g = 41;
                    self.short_h = 218;
                    self.short_i = 15;
                    self.short_j = 6;
                    self.short_k = 111;
                    self.short_l = 29;
                    self.short_m = 129;
                    self.short_n = 206;
                    self.short_o = 4;
                    self.short_p = 7;
                }
                15 => {
                    self.short_a = 17;
                    self.short_b = 25;
                    self.short_c = 240;
                    self.short_d = 29;
                    self.short_e = 4;
                    self.short_f = 18;
                    self.short_g = 41;
                    self.short_h = 43;
                    self.short_i = 29;
                    self.short_j = 28;
                    self.short_k = 250;
                    self.short_l = 12;
                    self.short_m = 261;
                    self.short_n = 9;
                    self.short_o = 5;
                    self.short_p = 79;
                }
                _ => {
                    self.short_a = 5;
                    self.short_b = 3;
                    self.short_c = 23;
                    self.short_d = 29;
                    self.short_e = 3;
                    self.short_f = 257;
                    self.short_g = 199;
                    self.short_h = 252;
                    self.short_i = 132;
                    self.short_j = 18;
                    self.short_k = 11;
                    self.short_l = 6;
                    self.short_m = 30;
                    self.short_n = 27;
                    self.short_o = 7;
                    self.short_p = 8;
                }
            }
            self.prevclearcoat = clearcoat;
        }
        let reg4n: f64 = (1.0 - f64::powf(1.0 - f64::from(control_reso), 2.0)) * 0.0336;
        let mut derez: f64 = 1.0;
        derez = (derez / overallscale).clamp(0.0001, 1.0);
        let bez_fraction: i32 = (1.0 / derez) as i32;
        let mut bez_trim: f64 = f64::from(bez_fraction) / (f64::from(bez_fraction) + 1.0);
        derez = 1.0 / f64::from(bez_fraction);
        bez_trim = 1.0 - derez * bez_trim;
        let wet: f64 = 1.0 - f64::powf(1.0 - f64::from(control_depth), 2.0);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            self.bez[BEZ_CYCLE] += derez;
            self.bez[BEZ_SAMP_L] += input_sample_r * derez;
            self.bez[BEZ_SAMP_R] += input_sample_l * derez;
            if self.bez[BEZ_CYCLE] > 1.0 {
                self.bez[BEZ_CYCLE] = 0.0;
                let mut dualmono_sample_l: f64 = self.bez[BEZ_SAMP_L];
                self.b4_al[self.c4_al as usize] = dualmono_sample_l + self.g4_al * reg4n;
                self.b4_bl[self.c4_bl as usize] = dualmono_sample_l + self.g4_bl * reg4n;
                self.b4_cl[self.c4_cl as usize] = dualmono_sample_l + self.g4_cl * reg4n;
                self.b4_dl[self.c4_dl as usize] = dualmono_sample_l + self.g4_dl * reg4n;
                self.c4_al += 1;
                if self.c4_al < 0 || self.c4_al > self.short_a {
                    self.c4_al = 0;
                }
                self.c4_bl += 1;
                if self.c4_bl < 0 || self.c4_bl > self.short_b {
                    self.c4_bl = 0;
                }
                self.c4_cl += 1;
                if self.c4_cl < 0 || self.c4_cl > self.short_c {
                    self.c4_cl = 0;
                }
                self.c4_dl += 1;
                if self.c4_dl < 0 || self.c4_dl > self.short_d {
                    self.c4_dl = 0;
                }
                let mut h_a: f64 = self.b4_al[(self.c4_al
                    - (if self.c4_al > self.short_a {
                        self.short_a + 1
                    } else {
                        0
                    })) as usize];
                let mut h_b: f64 = self.b4_bl[(self.c4_bl
                    - (if self.c4_bl > self.short_b {
                        self.short_b + 1
                    } else {
                        0
                    })) as usize];
                let mut h_c: f64 = self.b4_cl[(self.c4_cl
                    - (if self.c4_cl > self.short_c {
                        self.short_c + 1
                    } else {
                        0
                    })) as usize];
                let mut h_d: f64 = self.b4_dl[(self.c4_dl
                    - (if self.c4_dl > self.short_d {
                        self.short_d + 1
                    } else {
                        0
                    })) as usize];
                self.b4_el[self.c4_el as usize] = h_a - (h_b + h_c + h_d);
                self.b4_fl[self.c4_fl as usize] = h_b - (h_a + h_c + h_d);
                self.b4_gl[self.c4_gl as usize] = h_c - (h_a + h_b + h_d);
                self.b4_hl[self.c4_hl as usize] = h_d - (h_a + h_b + h_c);
                self.c4_el += 1;
                if self.c4_el < 0 || self.c4_el > self.short_e {
                    self.c4_el = 0;
                }
                self.c4_fl += 1;
                if self.c4_fl < 0 || self.c4_fl > self.short_f {
                    self.c4_fl = 0;
                }
                self.c4_gl += 1;
                if self.c4_gl < 0 || self.c4_gl > self.short_g {
                    self.c4_gl = 0;
                }
                self.c4_hl += 1;
                if self.c4_hl < 0 || self.c4_hl > self.short_h {
                    self.c4_hl = 0;
                }
                h_a = self.b4_el[(self.c4_el
                    - (if self.c4_el > self.short_e {
                        self.short_e + 1
                    } else {
                        0
                    })) as usize];
                h_b = self.b4_fl[(self.c4_fl
                    - (if self.c4_fl > self.short_f {
                        self.short_f + 1
                    } else {
                        0
                    })) as usize];
                h_c = self.b4_gl[(self.c4_gl
                    - (if self.c4_gl > self.short_g {
                        self.short_g + 1
                    } else {
                        0
                    })) as usize];
                h_d = self.b4_hl[(self.c4_hl
                    - (if self.c4_hl > self.short_h {
                        self.short_h + 1
                    } else {
                        0
                    })) as usize];
                self.b4_il[self.c4_il as usize] = h_a - (h_b + h_c + h_d);
                self.b4_jl[self.c4_jl as usize] = h_b - (h_a + h_c + h_d);
                self.b4_kl[self.c4_kl as usize] = h_c - (h_a + h_b + h_d);
                self.b4_ll[self.c4_ll as usize] = h_d - (h_a + h_b + h_c);
                self.c4_il += 1;
                if self.c4_il < 0 || self.c4_il > self.short_i {
                    self.c4_il = 0;
                }
                self.c4_jl += 1;
                if self.c4_jl < 0 || self.c4_jl > self.short_j {
                    self.c4_jl = 0;
                }
                self.c4_kl += 1;
                if self.c4_kl < 0 || self.c4_kl > self.short_k {
                    self.c4_kl = 0;
                }
                self.c4_ll += 1;
                if self.c4_ll < 0 || self.c4_ll > self.short_l {
                    self.c4_ll = 0;
                }
                h_a = self.b4_il[(self.c4_il
                    - (if self.c4_il > self.short_i {
                        self.short_i + 1
                    } else {
                        0
                    })) as usize];
                h_b = self.b4_jl[(self.c4_jl
                    - (if self.c4_jl > self.short_j {
                        self.short_j + 1
                    } else {
                        0
                    })) as usize];
                h_c = self.b4_kl[(self.c4_kl
                    - (if self.c4_kl > self.short_k {
                        self.short_k + 1
                    } else {
                        0
                    })) as usize];
                h_d = self.b4_ll[(self.c4_ll
                    - (if self.c4_ll > self.short_l {
                        self.short_l + 1
                    } else {
                        0
                    })) as usize];
                self.b4_ml[self.c4_ml as usize] = h_a - (h_b + h_c + h_d);
                self.b4_nl[self.c4_nl as usize] = h_b - (h_a + h_c + h_d);
                self.b4_ol[self.c4_ol as usize] = h_c - (h_a + h_b + h_d);
                self.b4_pl[self.c4_pl as usize] = h_d - (h_a + h_b + h_c);
                self.c4_ml += 1;
                if self.c4_ml < 0 || self.c4_ml > self.short_m {
                    self.c4_ml = 0;
                }
                self.c4_nl += 1;
                if self.c4_nl < 0 || self.c4_nl > self.short_n {
                    self.c4_nl = 0;
                }
                self.c4_ol += 1;
                if self.c4_ol < 0 || self.c4_ol > self.short_o {
                    self.c4_ol = 0;
                }
                self.c4_pl += 1;
                if self.c4_pl < 0 || self.c4_pl > self.short_p {
                    self.c4_pl = 0;
                }
                h_a = self.b4_ml[(self.c4_ml
                    - (if self.c4_ml > self.short_m {
                        self.short_m + 1
                    } else {
                        0
                    })) as usize];
                h_b = self.b4_nl[(self.c4_nl
                    - (if self.c4_nl > self.short_n {
                        self.short_n + 1
                    } else {
                        0
                    })) as usize];
                h_c = self.b4_ol[(self.c4_ol
                    - (if self.c4_ol > self.short_o {
                        self.short_o + 1
                    } else {
                        0
                    })) as usize];
                h_d = self.b4_pl[(self.c4_pl
                    - (if self.c4_pl > self.short_p {
                        self.short_p + 1
                    } else {
                        0
                    })) as usize];
                self.g4_al = h_a - (h_b + h_c + h_d);
                self.g4_bl = h_b - (h_a + h_c + h_d);
                self.g4_cl = h_c - (h_a + h_b + h_d);
                self.g4_dl = h_d - (h_a + h_b + h_c);
                dualmono_sample_l = (h_a + h_b + h_c + h_d) * 0.125;
                let mut dualmono_sample_r: f64 = self.bez[BEZ_SAMP_R];
                self.b4_dr[self.c4_dr as usize] = dualmono_sample_r + self.g4_dr * reg4n;
                self.b4_hr[self.c4_hr as usize] = dualmono_sample_r + self.g4_hr * reg4n;
                self.b4_lr[self.c4_lr as usize] = dualmono_sample_r + self.g4_lr * reg4n;
                self.b4_pr[self.c4_pr as usize] = dualmono_sample_r + self.g4_pr * reg4n;
                self.c4_dr += 1;
                if self.c4_dr < 0 || self.c4_dr > self.short_d {
                    self.c4_dr = 0;
                }
                self.c4_hr += 1;
                if self.c4_hr < 0 || self.c4_hr > self.short_h {
                    self.c4_hr = 0;
                }
                self.c4_lr += 1;
                if self.c4_lr < 0 || self.c4_lr > self.short_l {
                    self.c4_lr = 0;
                }
                self.c4_pr += 1;
                if self.c4_pr < 0 || self.c4_pr > self.short_p {
                    self.c4_pr = 0;
                }
                h_a = self.b4_dr[(self.c4_dr
                    - (if self.c4_dr > self.short_d {
                        self.short_d + 1
                    } else {
                        0
                    })) as usize];
                h_b = self.b4_hr[(self.c4_hr
                    - (if self.c4_hr > self.short_h {
                        self.short_h + 1
                    } else {
                        0
                    })) as usize];
                h_c = self.b4_lr[(self.c4_lr
                    - (if self.c4_lr > self.short_l {
                        self.short_l + 1
                    } else {
                        0
                    })) as usize];
                h_d = self.b4_pr[(self.c4_pr
                    - (if self.c4_pr > self.short_p {
                        self.short_p + 1
                    } else {
                        0
                    })) as usize];
                self.b4_cr[self.c4_cr as usize] = h_a - (h_b + h_c + h_d);
                self.b4_gr[self.c4_gr as usize] = h_b - (h_a + h_c + h_d);
                self.b4_kr[self.c4_kr as usize] = h_c - (h_a + h_b + h_d);
                self.b4_or[self.c4_or as usize] = h_d - (h_a + h_b + h_c);
                self.c4_cr += 1;
                if self.c4_cr < 0 || self.c4_cr > self.short_c {
                    self.c4_cr = 0;
                }
                self.c4_gr += 1;
                if self.c4_gr < 0 || self.c4_gr > self.short_g {
                    self.c4_gr = 0;
                }
                self.c4_kr += 1;
                if self.c4_kr < 0 || self.c4_kr > self.short_k {
                    self.c4_kr = 0;
                }
                self.c4_or += 1;
                if self.c4_or < 0 || self.c4_or > self.short_o {
                    self.c4_or = 0;
                }
                h_a = self.b4_cr[(self.c4_cr
                    - (if self.c4_cr > self.short_c {
                        self.short_c + 1
                    } else {
                        0
                    })) as usize];
                h_b = self.b4_gr[(self.c4_gr
                    - (if self.c4_gr > self.short_g {
                        self.short_g + 1
                    } else {
                        0
                    })) as usize];
                h_c = self.b4_kr[(self.c4_kr
                    - (if self.c4_kr > self.short_k {
                        self.short_k + 1
                    } else {
                        0
                    })) as usize];
                h_d = self.b4_or[(self.c4_or
                    - (if self.c4_or > self.short_o {
                        self.short_o + 1
                    } else {
                        0
                    })) as usize];
                self.b4_br[self.c4_br as usize] = h_a - (h_b + h_c + h_d);
                self.b4_fr[self.c4_fr as usize] = h_b - (h_a + h_c + h_d);
                self.b4_jr[self.c4_jr as usize] = h_c - (h_a + h_b + h_d);
                self.b4_nr[self.c4_nr as usize] = h_d - (h_a + h_b + h_c);
                self.c4_br += 1;
                if self.c4_br < 0 || self.c4_br > self.short_b {
                    self.c4_br = 0;
                }
                self.c4_fr += 1;
                if self.c4_fr < 0 || self.c4_fr > self.short_f {
                    self.c4_fr = 0;
                }
                self.c4_jr += 1;
                if self.c4_jr < 0 || self.c4_jr > self.short_j {
                    self.c4_jr = 0;
                }
                self.c4_nr += 1;
                if self.c4_nr < 0 || self.c4_nr > self.short_n {
                    self.c4_nr = 0;
                }
                h_a = self.b4_br[(self.c4_br
                    - (if self.c4_br > self.short_b {
                        self.short_b + 1
                    } else {
                        0
                    })) as usize];
                h_b = self.b4_fr[(self.c4_fr
                    - (if self.c4_fr > self.short_f {
                        self.short_f + 1
                    } else {
                        0
                    })) as usize];
                h_c = self.b4_jr[(self.c4_jr
                    - (if self.c4_jr > self.short_j {
                        self.short_j + 1
                    } else {
                        0
                    })) as usize];
                h_d = self.b4_nr[(self.c4_nr
                    - (if self.c4_nr > self.short_n {
                        self.short_n + 1
                    } else {
                        0
                    })) as usize];
                self.b4_ar[self.c4_ar as usize] = h_a - (h_b + h_c + h_d);
                self.b4_er[self.c4_er as usize] = h_b - (h_a + h_c + h_d);
                self.b4_ir[self.c4_ir as usize] = h_c - (h_a + h_b + h_d);
                self.b4_mr[self.c4_mr as usize] = h_d - (h_a + h_b + h_c);
                self.c4_ar += 1;
                if self.c4_ar < 0 || self.c4_ar > self.short_a {
                    self.c4_ar = 0;
                }
                self.c4_er += 1;
                if self.c4_er < 0 || self.c4_er > self.short_e {
                    self.c4_er = 0;
                }
                self.c4_ir += 1;
                if self.c4_ir < 0 || self.c4_ir > self.short_i {
                    self.c4_ir = 0;
                }
                self.c4_mr += 1;
                if self.c4_mr < 0 || self.c4_mr > self.short_m {
                    self.c4_mr = 0;
                }
                h_a = self.b4_ar[(self.c4_ar
                    - (if self.c4_ar > self.short_a {
                        self.short_a + 1
                    } else {
                        0
                    })) as usize];
                h_b = self.b4_er[(self.c4_er
                    - (if self.c4_er > self.short_e {
                        self.short_e + 1
                    } else {
                        0
                    })) as usize];
                h_c = self.b4_ir[(self.c4_ir
                    - (if self.c4_ir > self.short_i {
                        self.short_i + 1
                    } else {
                        0
                    })) as usize];
                h_d = self.b4_mr[(self.c4_mr
                    - (if self.c4_mr > self.short_m {
                        self.short_m + 1
                    } else {
                        0
                    })) as usize];
                self.g4_dr = h_a - (h_b + h_c + h_d);
                self.g4_hr = h_b - (h_a + h_c + h_d);
                self.g4_lr = h_c - (h_a + h_b + h_d);
                self.g4_pr = h_d - (h_a + h_b + h_c);
                dualmono_sample_r = (h_a + h_b + h_c + h_d) * 0.125;
                self.bez[BEZ_CL] = self.bez[BEZ_BL];
                self.bez[BEZ_BL] = self.bez[BEZ_AL];
                self.bez[BEZ_AL] = dualmono_sample_r;
                self.bez[BEZ_SAMP_L] = 0.0;
                self.bez[BEZ_CR] = self.bez[BEZ_BR];
                self.bez[BEZ_BR] = self.bez[BEZ_AR];
                self.bez[BEZ_AR] = dualmono_sample_l;
                self.bez[BEZ_SAMP_R] = 0.0;
            }
            let x_: f64 = self.bez[BEZ_CYCLE] * bez_trim;
            let cbl: f64 = self.bez[BEZ_CL] * (1.0 - x_) + self.bez[BEZ_BL] * x_;
            let cbr: f64 = self.bez[BEZ_CR] * (1.0 - x_) + self.bez[BEZ_BR] * x_;
            let bal: f64 = self.bez[BEZ_BL] * (1.0 - x_) + self.bez[BEZ_AL] * x_;
            let bar: f64 = self.bez[BEZ_BR] * (1.0 - x_) + self.bez[BEZ_AR] * x_;
            input_sample_l = (self.bez[BEZ_BL] + cbl * (1.0 - x_) + bal * x_) * 0.125;
            input_sample_r = (self.bez[BEZ_BR] + cbr * (1.0 - x_) + bar * x_) * 0.125;
            input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
            input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
