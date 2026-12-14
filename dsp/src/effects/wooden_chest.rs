//! WoodenChest · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "WoodenChest",
    "rswdch",
    &[
        Parameter::new("Select", 0.0).curve(|x| (x * 16.999).trunc()),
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
const D4_A: i32 = 380;
const D4_B: i32 = 343;
const D4_C: i32 = 370;
const D4_D: i32 = 384;
const D4_E: i32 = 363;
const D4_F: i32 = 414;
const D4_G: i32 = 366;
const D4_H: i32 = 378;
const D4_I: i32 = 401;
const D4_J: i32 = 400;
const D4_K: i32 = 360;
const D4_L: i32 = 384;
const D4_M: i32 = 391;
const D4_N: i32 = 353;
const D4_O: i32 = 382;
const D4_P: i32 = 345;
#[derive(Debug)]
struct State {
    l_a: Box<[f64]>,
    l_b: Box<[f64]>,
    l_c: Box<[f64]>,
    l_d: Box<[f64]>,
    l_e: Box<[f64]>,
    l_f: Box<[f64]>,
    l_g: Box<[f64]>,
    l_h: Box<[f64]>,
    l_i: Box<[f64]>,
    l_j: Box<[f64]>,
    l_k: Box<[f64]>,
    l_l: Box<[f64]>,
    l_m: Box<[f64]>,
    l_n: Box<[f64]>,
    l_o: Box<[f64]>,
    l_p: Box<[f64]>,
    r_a: Box<[f64]>,
    r_b: Box<[f64]>,
    r_c: Box<[f64]>,
    r_d: Box<[f64]>,
    r_e: Box<[f64]>,
    r_f: Box<[f64]>,
    r_g: Box<[f64]>,
    r_h: Box<[f64]>,
    r_i: Box<[f64]>,
    r_j: Box<[f64]>,
    r_k: Box<[f64]>,
    r_l: Box<[f64]>,
    r_m: Box<[f64]>,
    r_n: Box<[f64]>,
    r_o: Box<[f64]>,
    r_p: Box<[f64]>,
    c_la: i32,
    c_lb: i32,
    c_lc: i32,
    c_ld: i32,
    c_le: i32,
    c_lf: i32,
    c_lg: i32,
    c_lh: i32,
    c_li: i32,
    c_lj: i32,
    c_lk: i32,
    c_ll: i32,
    c_lm: i32,
    c_ln: i32,
    c_lo: i32,
    c_lp: i32,
    c_ra: i32,
    c_rb: i32,
    c_rc: i32,
    c_rd: i32,
    c_re: i32,
    c_rf: i32,
    c_rg: i32,
    c_rh: i32,
    c_ri: i32,
    c_rj: i32,
    c_rk: i32,
    c_rl: i32,
    c_rm: i32,
    c_rn: i32,
    c_ro: i32,
    c_rp: i32,
    f_al: f64,
    f_bl: f64,
    f_cl: f64,
    f_dl: f64,
    h_al: f64,
    h_bl: f64,
    h_cl: f64,
    h_dl: f64,
    h_el: f64,
    f_dr: f64,
    f_hr: f64,
    f_lr: f64,
    f_pr: f64,
    h_ar: f64,
    h_br: f64,
    h_cr: f64,
    h_dr: f64,
    h_er: f64,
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
            l_a: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_a), 0.0, 385),
            l_b: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_b), 0.0, 348),
            l_c: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_c), 0.0, 375),
            l_d: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_d), 0.0, 389),
            l_e: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_e), 0.0, 368),
            l_f: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_f), 0.0, 419),
            l_g: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_g), 0.0, 371),
            l_h: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_h), 0.0, 383),
            l_i: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_i), 0.0, 406),
            l_j: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_j), 0.0, 405),
            l_k: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_k), 0.0, 365),
            l_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_l), 0.0, 389),
            l_m: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_m), 0.0, 396),
            l_n: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_n), 0.0, 358),
            l_o: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_o), 0.0, 387),
            l_p: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_p), 0.0, 350),
            r_a: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_a), 0.0, 385),
            r_b: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_b), 0.0, 348),
            r_c: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_c), 0.0, 375),
            r_d: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_d), 0.0, 389),
            r_e: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_e), 0.0, 368),
            r_f: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_f), 0.0, 419),
            r_g: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_g), 0.0, 371),
            r_h: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_h), 0.0, 383),
            r_i: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_i), 0.0, 406),
            r_j: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_j), 0.0, 405),
            r_k: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_k), 0.0, 365),
            r_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_l), 0.0, 389),
            r_m: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_m), 0.0, 396),
            r_n: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_n), 0.0, 358),
            r_o: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_o), 0.0, 387),
            r_p: crate::buffer(old.map(|s| &mut s.r_p), 0.0, 350),
            c_la: 1,
            c_lb: 1,
            c_lc: 1,
            c_ld: 1,
            c_le: 1,
            c_lf: 1,
            c_lg: 1,
            c_lh: 1,
            c_li: 1,
            c_lj: 1,
            c_lk: 1,
            c_ll: 1,
            c_lm: 1,
            c_ln: 1,
            c_lo: 1,
            c_lp: 1,
            c_ra: 1,
            c_rb: 1,
            c_rc: 1,
            c_rd: 1,
            c_re: 1,
            c_rf: 1,
            c_rg: 1,
            c_rh: 1,
            c_ri: 1,
            c_rj: 1,
            c_rk: 1,
            c_rl: 1,
            c_rm: 1,
            c_rn: 1,
            c_ro: 1,
            c_rp: 1,
            f_al: 0.0,
            f_bl: 0.0,
            f_cl: 0.0,
            f_dl: 0.0,
            h_al: 0.0,
            h_bl: 0.0,
            h_cl: 0.0,
            h_dl: 0.0,
            h_el: 0.0,
            f_dr: 0.0,
            f_hr: 0.0,
            f_lr: 0.0,
            f_pr: 0.0,
            h_ar: 0.0,
            h_br: 0.0,
            h_cr: 0.0,
            h_dr: 0.0,
            h_er: 0.0,
            bez: [0.0; 9],
            short_a: 350,
            short_b: 10,
            short_c: 21,
            short_d: 76,
            short_e: 80,
            short_f: 72,
            short_g: 40,
            short_h: 108,
            short_i: 83,
            short_j: 7,
            short_k: 47,
            short_l: 33,
            short_m: 38,
            short_n: 65,
            short_o: 29,
            short_p: 5,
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
                let mut x: i32 = 0;
                while x < D4_A + 2 {
                    self.l_a[x as usize] = f64::from(0.0f32);
                    self.r_a[x as usize] = f64::from(0.0f32);
                    x += 1;
                }
            }
            {
                let mut x: i32 = 0;
                while x < D4_B + 2 {
                    self.l_b[x as usize] = f64::from(0.0f32);
                    self.r_b[x as usize] = f64::from(0.0f32);
                    x += 1;
                }
            }
            {
                let mut x: i32 = 0;
                while x < D4_C + 2 {
                    self.l_c[x as usize] = f64::from(0.0f32);
                    self.r_c[x as usize] = f64::from(0.0f32);
                    x += 1;
                }
            }
            {
                let mut x: i32 = 0;
                while x < D4_D + 2 {
                    self.l_d[x as usize] = f64::from(0.0f32);
                    self.r_d[x as usize] = f64::from(0.0f32);
                    x += 1;
                }
            }
            {
                let mut x: i32 = 0;
                while x < D4_E + 2 {
                    self.l_e[x as usize] = f64::from(0.0f32);
                    self.r_e[x as usize] = f64::from(0.0f32);
                    x += 1;
                }
            }
            {
                let mut x: i32 = 0;
                while x < D4_F + 2 {
                    self.l_f[x as usize] = f64::from(0.0f32);
                    self.r_f[x as usize] = f64::from(0.0f32);
                    x += 1;
                }
            }
            {
                let mut x: i32 = 0;
                while x < D4_G + 2 {
                    self.l_g[x as usize] = f64::from(0.0f32);
                    self.r_g[x as usize] = f64::from(0.0f32);
                    x += 1;
                }
            }
            {
                let mut x: i32 = 0;
                while x < D4_H + 2 {
                    self.l_h[x as usize] = f64::from(0.0f32);
                    self.r_h[x as usize] = f64::from(0.0f32);
                    x += 1;
                }
            }
            {
                let mut x: i32 = 0;
                while x < D4_I + 2 {
                    self.l_i[x as usize] = f64::from(0.0f32);
                    self.r_i[x as usize] = f64::from(0.0f32);
                    x += 1;
                }
            }
            {
                let mut x: i32 = 0;
                while x < D4_J + 2 {
                    self.l_j[x as usize] = f64::from(0.0f32);
                    self.r_j[x as usize] = f64::from(0.0f32);
                    x += 1;
                }
            }
            {
                let mut x: i32 = 0;
                while x < D4_K + 2 {
                    self.l_k[x as usize] = f64::from(0.0f32);
                    self.r_k[x as usize] = f64::from(0.0f32);
                    x += 1;
                }
            }
            {
                let mut x: i32 = 0;
                while x < D4_L + 2 {
                    self.l_l[x as usize] = f64::from(0.0f32);
                    self.r_l[x as usize] = f64::from(0.0f32);
                    x += 1;
                }
            }
            {
                let mut x: i32 = 0;
                while x < D4_M + 2 {
                    self.l_m[x as usize] = f64::from(0.0f32);
                    self.r_m[x as usize] = f64::from(0.0f32);
                    x += 1;
                }
            }
            {
                let mut x: i32 = 0;
                while x < D4_N + 2 {
                    self.l_n[x as usize] = f64::from(0.0f32);
                    self.r_n[x as usize] = f64::from(0.0f32);
                    x += 1;
                }
            }
            {
                let mut x: i32 = 0;
                while x < D4_O + 2 {
                    self.l_o[x as usize] = f64::from(0.0f32);
                    self.r_o[x as usize] = f64::from(0.0f32);
                    x += 1;
                }
            }
            {
                let mut x: i32 = 0;
                while x < D4_P + 2 {
                    self.l_p[x as usize] = f64::from(0.0f32);
                    self.r_p[x as usize] = f64::from(0.0f32);
                    x += 1;
                }
            }
            self.c_la = {
                self.c_lb = {
                    self.c_lc = {
                        self.c_ld = {
                            self.c_le = {
                                self.c_lf = {
                                    self.c_lh = 1;
                                    self.c_lg = self.c_lh;
                                    self.c_lg
                                };
                                self.c_lf
                            };
                            self.c_le
                        };
                        self.c_ld
                    };
                    self.c_lc
                };
                self.c_lb
            };
            self.c_li = {
                self.c_lj = {
                    self.c_lk = {
                        self.c_ll = {
                            self.c_lm = {
                                self.c_ln = {
                                    self.c_lp = 1;
                                    self.c_lo = self.c_lp;
                                    self.c_lo
                                };
                                self.c_ln
                            };
                            self.c_lm
                        };
                        self.c_ll
                    };
                    self.c_lk
                };
                self.c_lj
            };
            self.c_ra = {
                self.c_rb = {
                    self.c_rc = {
                        self.c_rd = {
                            self.c_re = {
                                self.c_rf = {
                                    self.c_rh = 1;
                                    self.c_rg = self.c_rh;
                                    self.c_rg
                                };
                                self.c_rf
                            };
                            self.c_re
                        };
                        self.c_rd
                    };
                    self.c_rc
                };
                self.c_rb
            };
            self.c_ri = {
                self.c_rj = {
                    self.c_rk = {
                        self.c_rl = {
                            self.c_rm = {
                                self.c_rn = {
                                    self.c_rp = 1;
                                    self.c_ro = self.c_rp;
                                    self.c_ro
                                };
                                self.c_rn
                            };
                            self.c_rm
                        };
                        self.c_rl
                    };
                    self.c_rk
                };
                self.c_rj
            };
            match clearcoat {
                0 => {
                    self.short_a = 350;
                    self.short_b = 10;
                    self.short_c = 21;
                    self.short_d = 76;
                    self.short_e = 80;
                    self.short_f = 72;
                    self.short_g = 40;
                    self.short_h = 108;
                    self.short_i = 83;
                    self.short_j = 7;
                    self.short_k = 47;
                    self.short_l = 33;
                    self.short_m = 38;
                    self.short_n = 65;
                    self.short_o = 29;
                    self.short_p = 5;
                }
                1 => {
                    self.short_a = 4;
                    self.short_b = 134;
                    self.short_c = 90;
                    self.short_d = 29;
                    self.short_e = 70;
                    self.short_f = 71;
                    self.short_g = 23;
                    self.short_h = 22;
                    self.short_i = 96;
                    self.short_j = 135;
                    self.short_k = 115;
                    self.short_l = 23;
                    self.short_m = 390;
                    self.short_n = 59;
                    self.short_o = 9;
                    self.short_p = 26;
                }
                2 => {
                    self.short_a = 51;
                    self.short_b = 131;
                    self.short_c = 80;
                    self.short_d = 6;
                    self.short_e = 95;
                    self.short_f = 414;
                    self.short_g = 88;
                    self.short_h = 40;
                    self.short_i = 113;
                    self.short_j = 19;
                    self.short_k = 65;
                    self.short_l = 47;
                    self.short_m = 15;
                    self.short_n = 131;
                    self.short_o = 33;
                    self.short_p = 7;
                }
                3 => {
                    self.short_a = 75;
                    self.short_b = 44;
                    self.short_c = 164;
                    self.short_d = 95;
                    self.short_e = 26;
                    self.short_f = 123;
                    self.short_g = 115;
                    self.short_h = 69;
                    self.short_i = 386;
                    self.short_j = 57;
                    self.short_k = 8;
                    self.short_l = 90;
                    self.short_m = 28;
                    self.short_n = 32;
                    self.short_o = 4;
                    self.short_p = 37;
                }
                4 => {
                    self.short_a = 17;
                    self.short_b = 269;
                    self.short_c = 291;
                    self.short_d = 29;
                    self.short_e = 31;
                    self.short_f = 37;
                    self.short_g = 41;
                    self.short_h = 47;
                    self.short_i = 19;
                    self.short_j = 28;
                    self.short_k = 12;
                    self.short_l = 5;
                    self.short_m = 16;
                    self.short_n = 33;
                    self.short_o = 5;
                    self.short_p = 244;
                }
                5 => {
                    self.short_a = 17;
                    self.short_b = 19;
                    self.short_c = 16;
                    self.short_d = 29;
                    self.short_e = 31;
                    self.short_f = 37;
                    self.short_g = 281;
                    self.short_h = 3;
                    self.short_i = 24;
                    self.short_j = 53;
                    self.short_k = 300;
                    self.short_l = 5;
                    self.short_m = 67;
                    self.short_n = 49;
                    self.short_o = 3;
                    self.short_p = 265;
                }
                6 => {
                    self.short_a = 17;
                    self.short_b = 19;
                    self.short_c = 285;
                    self.short_d = 16;
                    self.short_e = 30;
                    self.short_f = 37;
                    self.short_g = 41;
                    self.short_h = 5;
                    self.short_i = 3;
                    self.short_j = 53;
                    self.short_k = 59;
                    self.short_l = 11;
                    self.short_m = 281;
                    self.short_n = 9;
                    self.short_o = 5;
                    self.short_p = 254;
                }
                7 => {
                    self.short_a = 39;
                    self.short_b = 30;
                    self.short_c = 41;
                    self.short_d = 256;
                    self.short_e = 50;
                    self.short_f = 15;
                    self.short_g = 3;
                    self.short_h = 19;
                    self.short_i = 41;
                    self.short_j = 64;
                    self.short_k = 272;
                    self.short_l = 300;
                    self.short_m = 252;
                    self.short_n = 27;
                    self.short_o = 68;
                    self.short_p = 297;
                }
                8 => {
                    self.short_a = 255;
                    self.short_b = 235;
                    self.short_c = 271;
                    self.short_d = 94;
                    self.short_e = 58;
                    self.short_f = 21;
                    self.short_g = 18;
                    self.short_h = 36;
                    self.short_i = 29;
                    self.short_j = 251;
                    self.short_k = 25;
                    self.short_l = 32;
                    self.short_m = 273;
                    self.short_n = 19;
                    self.short_o = 62;
                    self.short_p = 47;
                }
                9 => {
                    self.short_a = 320;
                    self.short_b = 39;
                    self.short_c = 342;
                    self.short_d = 29;
                    self.short_e = 292;
                    self.short_f = 306;
                    self.short_g = 53;
                    self.short_h = 13;
                    self.short_i = 349;
                    self.short_j = 354;
                    self.short_k = 46;
                    self.short_l = 8;
                    self.short_m = 72;
                    self.short_n = 78;
                    self.short_o = 52;
                    self.short_p = 41;
                }
                10 => {
                    self.short_a = 48;
                    self.short_b = 323;
                    self.short_c = 49;
                    self.short_d = 358;
                    self.short_e = 93;
                    self.short_f = 39;
                    self.short_g = 15;
                    self.short_h = 7;
                    self.short_i = 19;
                    self.short_j = 341;
                    self.short_k = 23;
                    self.short_l = 59;
                    self.short_m = 357;
                    self.short_n = 353;
                    self.short_o = 12;
                    self.short_p = 345;
                }
                11 => {
                    self.short_a = 350;
                    self.short_b = 343;
                    self.short_c = 22;
                    self.short_d = 384;
                    self.short_e = 29;
                    self.short_f = 42;
                    self.short_g = 5;
                    self.short_h = 44;
                    self.short_i = 394;
                    self.short_j = 400;
                    self.short_k = 4;
                    self.short_l = 380;
                    self.short_m = 115;
                    self.short_n = 30;
                    self.short_o = 11;
                    self.short_p = 172;
                }
                12 => {
                    self.short_a = 380;
                    self.short_b = 15;
                    self.short_c = 370;
                    self.short_d = 349;
                    self.short_e = 363;
                    self.short_f = 61;
                    self.short_g = 343;
                    self.short_h = 26;
                    self.short_i = 24;
                    self.short_j = 35;
                    self.short_k = 47;
                    self.short_l = 38;
                    self.short_m = 99;
                    self.short_n = 101;
                    self.short_o = 382;
                    self.short_p = 19;
                }
                13 => {
                    self.short_a = 27;
                    self.short_b = 339;
                    self.short_c = 17;
                    self.short_d = 44;
                    self.short_e = 27;
                    self.short_f = 332;
                    self.short_g = 32;
                    self.short_h = 29;
                    self.short_i = 379;
                    self.short_j = 356;
                    self.short_k = 342;
                    self.short_l = 63;
                    self.short_m = 29;
                    self.short_n = 111;
                    self.short_o = 62;
                    self.short_p = 28;
                }
                14 => {
                    self.short_a = 35;
                    self.short_b = 34;
                    self.short_c = 287;
                    self.short_d = 65;
                    self.short_e = 141;
                    self.short_f = 368;
                    self.short_g = 366;
                    self.short_h = 318;
                    self.short_i = 69;
                    self.short_j = 356;
                    self.short_k = 360;
                    self.short_l = 48;
                    self.short_m = 80;
                    self.short_n = 64;
                    self.short_o = 18;
                    self.short_p = 13;
                }
                15 => {
                    self.short_a = 44;
                    self.short_b = 41;
                    self.short_c = 35;
                    self.short_d = 52;
                    self.short_e = 352;
                    self.short_f = 53;
                    self.short_g = 328;
                    self.short_h = 378;
                    self.short_i = 88;
                    self.short_j = 15;
                    self.short_k = 71;
                    self.short_l = 384;
                    self.short_m = 380;
                    self.short_n = 27;
                    self.short_o = 376;
                    self.short_p = 87;
                }
                _ => {
                    self.short_a = 81;
                    self.short_b = 34;
                    self.short_c = 38;
                    self.short_d = 69;
                    self.short_e = 10;
                    self.short_f = 35;
                    self.short_g = 19;
                    self.short_h = 22;
                    self.short_i = 401;
                    self.short_j = 372;
                    self.short_k = 153;
                    self.short_l = 382;
                    self.short_m = 391;
                    self.short_n = 352;
                    self.short_o = 26;
                    self.short_p = 55;
                }
            }
            self.prevclearcoat = clearcoat;
        }
        let regen: f64 = (1.0 - f64::powf(1.0 - f64::from(control_reso), 2.0)) * 0.04;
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
            self.bez[BEZ_SAMP_L] += input_sample_l * derez;
            self.bez[BEZ_SAMP_R] += input_sample_r * derez;
            if self.bez[BEZ_CYCLE] > 1.0 {
                self.bez[BEZ_CYCLE] = 0.0;
                input_sample_l = self.bez[BEZ_SAMP_L];
                input_sample_r = self.bez[BEZ_SAMP_R];
                self.l_a[self.c_la as usize] = self.f_al * regen + input_sample_l;
                self.l_b[self.c_lb as usize] = self.f_bl * regen + input_sample_l;
                self.l_c[self.c_lc as usize] = self.f_cl * regen + input_sample_l;
                self.l_d[self.c_ld as usize] = self.f_dl * regen + input_sample_l;
                self.r_d[self.c_rd as usize] = self.f_dr * regen + input_sample_r;
                self.r_h[self.c_rh as usize] = self.f_hr * regen + input_sample_r;
                self.r_l[self.c_rl as usize] = self.f_lr * regen + input_sample_r;
                self.r_p[self.c_rp as usize] = self.f_pr * regen + input_sample_r;
                self.c_la += 1;
                self.c_lb += 1;
                self.c_lc += 1;
                self.c_ld += 1;
                self.c_rd += 1;
                self.c_rh += 1;
                self.c_rl += 1;
                self.c_rp += 1;
                if self.c_la > self.short_a {
                    self.c_la = 0;
                }
                if self.c_lb > self.short_b {
                    self.c_lb = 0;
                }
                if self.c_lc > self.short_c {
                    self.c_lc = 0;
                }
                if self.c_ld > self.short_d {
                    self.c_ld = 0;
                }
                if self.c_rd > self.short_d {
                    self.c_rd = 0;
                }
                if self.c_rh > self.short_h {
                    self.c_rh = 0;
                }
                if self.c_rl > self.short_l {
                    self.c_rl = 0;
                }
                if self.c_rp > self.short_p {
                    self.c_rp = 0;
                }
                self.h_al = self.l_a[self.c_la as usize];
                self.h_bl = self.l_b[self.c_lb as usize];
                self.h_cl = self.l_c[self.c_lc as usize];
                self.h_dl = self.l_d[self.c_ld as usize];
                self.h_ar = self.r_d[self.c_rd as usize];
                self.h_br = self.r_h[self.c_rh as usize];
                self.h_cr = self.r_l[self.c_rl as usize];
                self.h_dr = self.r_p[self.c_rp as usize];
                self.h_el = -(self.h_al + self.h_bl + self.h_cl + self.h_dl);
                self.h_er = -(self.h_ar + self.h_br + self.h_cr + self.h_dr);
                self.l_e[self.c_le as usize] = self.h_al * f64::from(2.0f32) + self.h_el;
                self.l_f[self.c_lf as usize] = self.h_bl * f64::from(2.0f32) + self.h_el;
                self.l_g[self.c_lg as usize] = self.h_cl * f64::from(2.0f32) + self.h_el;
                self.l_h[self.c_lh as usize] = self.h_dl * f64::from(2.0f32) + self.h_el;
                self.r_c[self.c_rc as usize] = self.h_ar * f64::from(2.0f32) + self.h_er;
                self.r_g[self.c_rg as usize] = self.h_br * f64::from(2.0f32) + self.h_er;
                self.r_k[self.c_rk as usize] = self.h_cr * f64::from(2.0f32) + self.h_er;
                self.r_o[self.c_ro as usize] = self.h_dr * f64::from(2.0f32) + self.h_er;
                self.c_le += 1;
                self.c_lf += 1;
                self.c_lg += 1;
                self.c_lh += 1;
                self.c_rc += 1;
                self.c_rg += 1;
                self.c_rk += 1;
                self.c_ro += 1;
                if self.c_le > self.short_e {
                    self.c_le = 0;
                }
                if self.c_lf > self.short_f {
                    self.c_lf = 0;
                }
                if self.c_lg > self.short_g {
                    self.c_lg = 0;
                }
                if self.c_lh > self.short_h {
                    self.c_lh = 0;
                }
                if self.c_rc > self.short_c {
                    self.c_rc = 0;
                }
                if self.c_rg > self.short_g {
                    self.c_rg = 0;
                }
                if self.c_rk > self.short_k {
                    self.c_rk = 0;
                }
                if self.c_ro > self.short_o {
                    self.c_ro = 0;
                }
                self.h_al = self.l_e[self.c_le as usize];
                self.h_bl = self.l_f[self.c_lf as usize];
                self.h_cl = self.l_g[self.c_lg as usize];
                self.h_dl = self.l_h[self.c_lh as usize];
                self.h_ar = self.r_c[self.c_rc as usize];
                self.h_br = self.r_g[self.c_rg as usize];
                self.h_cr = self.r_k[self.c_rk as usize];
                self.h_dr = self.r_o[self.c_ro as usize];
                self.h_el = -(self.h_al + self.h_bl + self.h_cl + self.h_dl);
                self.h_er = -(self.h_ar + self.h_br + self.h_cr + self.h_dr);
                self.l_i[self.c_li as usize] = self.h_al * f64::from(2.0f32) + self.h_el;
                self.l_j[self.c_lj as usize] = self.h_bl * f64::from(2.0f32) + self.h_el;
                self.l_k[self.c_lk as usize] = self.h_cl * f64::from(2.0f32) + self.h_el;
                self.l_l[self.c_ll as usize] = self.h_dl * f64::from(2.0f32) + self.h_el;
                self.r_b[self.c_rb as usize] = self.h_ar * f64::from(2.0f32) + self.h_er;
                self.r_f[self.c_rf as usize] = self.h_br * f64::from(2.0f32) + self.h_er;
                self.r_j[self.c_rj as usize] = self.h_cr * f64::from(2.0f32) + self.h_er;
                self.r_n[self.c_rn as usize] = self.h_dr * f64::from(2.0f32) + self.h_er;
                self.c_li += 1;
                self.c_lj += 1;
                self.c_lk += 1;
                self.c_ll += 1;
                self.c_rb += 1;
                self.c_rf += 1;
                self.c_rj += 1;
                self.c_rn += 1;
                if self.c_li > self.short_i {
                    self.c_li = 0;
                }
                if self.c_lj > self.short_j {
                    self.c_lj = 0;
                }
                if self.c_lk > self.short_k {
                    self.c_lk = 0;
                }
                if self.c_ll > self.short_l {
                    self.c_ll = 0;
                }
                if self.c_rb > self.short_b {
                    self.c_rb = 0;
                }
                if self.c_rf > self.short_f {
                    self.c_rf = 0;
                }
                if self.c_rj > self.short_j {
                    self.c_rj = 0;
                }
                if self.c_rn > self.short_n {
                    self.c_rn = 0;
                }
                self.h_al = self.l_i[self.c_li as usize];
                self.h_bl = self.l_j[self.c_lj as usize];
                self.h_cl = self.l_k[self.c_lk as usize];
                self.h_dl = self.l_l[self.c_ll as usize];
                self.h_ar = self.r_b[self.c_rb as usize];
                self.h_br = self.r_f[self.c_rf as usize];
                self.h_cr = self.r_j[self.c_rj as usize];
                self.h_dr = self.r_n[self.c_rn as usize];
                self.h_el = -(self.h_al + self.h_bl + self.h_cl + self.h_dl);
                self.h_er = -(self.h_ar + self.h_br + self.h_cr + self.h_dr);
                self.l_m[self.c_lm as usize] = self.h_al * f64::from(2.0f32) + self.h_el;
                self.l_n[self.c_ln as usize] = self.h_bl * f64::from(2.0f32) + self.h_el;
                self.l_o[self.c_lo as usize] = self.h_cl * f64::from(2.0f32) + self.h_el;
                self.l_p[self.c_lp as usize] = self.h_dl * f64::from(2.0f32) + self.h_el;
                self.r_a[self.c_ra as usize] = self.h_ar * f64::from(2.0f32) + self.h_er;
                self.r_e[self.c_re as usize] = self.h_br * f64::from(2.0f32) + self.h_er;
                self.r_i[self.c_ri as usize] = self.h_cr * f64::from(2.0f32) + self.h_er;
                self.r_m[self.c_rm as usize] = self.h_dr * f64::from(2.0f32) + self.h_er;
                self.c_lm += 1;
                self.c_ln += 1;
                self.c_lo += 1;
                self.c_lp += 1;
                self.c_ra += 1;
                self.c_re += 1;
                self.c_ri += 1;
                self.c_rm += 1;
                if self.c_lm > self.short_m {
                    self.c_lm = 0;
                }
                if self.c_ln > self.short_n {
                    self.c_ln = 0;
                }
                if self.c_lo > self.short_o {
                    self.c_lo = 0;
                }
                if self.c_lp > self.short_p {
                    self.c_lp = 0;
                }
                if self.c_ra > self.short_a {
                    self.c_ra = 0;
                }
                if self.c_re > self.short_e {
                    self.c_re = 0;
                }
                if self.c_ri > self.short_i {
                    self.c_ri = 0;
                }
                if self.c_rm > self.short_m {
                    self.c_rm = 0;
                }
                self.h_al = self.l_m[self.c_lm as usize];
                self.h_bl = self.l_n[self.c_ln as usize];
                self.h_cl = self.l_o[self.c_lo as usize];
                self.h_dl = self.l_p[self.c_lp as usize];
                self.h_ar = self.r_a[self.c_ra as usize];
                self.h_br = self.r_e[self.c_re as usize];
                self.h_cr = self.r_i[self.c_ri as usize];
                self.h_dr = self.r_m[self.c_rm as usize];
                self.h_el = -(self.h_al + self.h_bl + self.h_cl + self.h_dl);
                self.h_er = -(self.h_ar + self.h_br + self.h_cr + self.h_dr);
                self.f_al = self.h_ar * f64::from(2.0f32) + self.h_er;
                self.f_bl = self.h_br * f64::from(2.0f32) + self.h_er;
                self.f_cl = self.h_cr * f64::from(2.0f32) + self.h_er;
                self.f_dl = self.h_dr * f64::from(2.0f32) + self.h_er;
                self.f_dr = self.h_al * f64::from(2.0f32) + self.h_el;
                self.f_hr = self.h_bl * f64::from(2.0f32) + self.h_el;
                self.f_lr = self.h_cl * f64::from(2.0f32) + self.h_el;
                self.f_pr = self.h_dl * f64::from(2.0f32) + self.h_el;
                input_sample_l =
                    (self.h_al + self.h_bl + self.h_cl + self.h_dl) * f64::from(0.0625f32);
                input_sample_r =
                    (self.h_ar + self.h_br + self.h_cr + self.h_dr) * f64::from(0.0625f32);
                self.bez[BEZ_CL] = self.bez[BEZ_BL];
                self.bez[BEZ_BL] = self.bez[BEZ_AL];
                self.bez[BEZ_AL] = input_sample_l;
                self.bez[BEZ_SAMP_L] = 0.0;
                self.bez[BEZ_CR] = self.bez[BEZ_BR];
                self.bez[BEZ_BR] = self.bez[BEZ_AR];
                self.bez[BEZ_AR] = input_sample_r;
                self.bez[BEZ_SAMP_R] = 0.0;
            }
            let x_: f64 = self.bez[BEZ_CYCLE] * bez_trim;
            let cbl: f64 = self.bez[BEZ_CL] * (1.0 - x_) + self.bez[BEZ_BL] * x_;
            let cbr: f64 = self.bez[BEZ_CR] * (1.0 - x_) + self.bez[BEZ_BR] * x_;
            let bal: f64 = self.bez[BEZ_BL] * (1.0 - x_) + self.bez[BEZ_AL] * x_;
            let bar: f64 = self.bez[BEZ_BR] * (1.0 - x_) + self.bez[BEZ_AR] * x_;
            input_sample_l = (self.bez[BEZ_BL] + cbl * (1.0 - x_) + bal * x_) * 0.25;
            input_sample_r = (self.bez[BEZ_BR] + cbr * (1.0 - x_) + bar * x_) * 0.25;
            input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
            input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            [*left_sample, *right_sample] = self
                .noise
                .output_decorrelated([input_sample_l, input_sample_r], precision);
        }
    }
}
