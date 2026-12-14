//! CloudCoat · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "CloudCoat",
    "rscloc",
    &[
        Parameter::new("Select", 0.5).curve(|x| (x * 16.999).trunc()),
        Parameter::new("Sustain", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

const KSHORT_A: i32 = 350;
const KSHORT_B: i32 = 1710;
const KSHORT_C: i32 = 1610;
const KSHORT_D: i32 = 835;
const KSHORT_E: i32 = 700;
const KSHORT_F: i32 = 1260;
const KSHORT_G: i32 = 1110;
const KSHORT_H: i32 = 1768;
const KSHORT_I: i32 = 280;
const KSHORT_J: i32 = 2645;
const KSHORT_K: i32 = 1410;
const KSHORT_L: i32 = 1175;
const KSHORT_M: i32 = 12;
const KSHORT_N: i32 = 3110;
const KSHORT_O: i32 = 120;
const KSHORT_P: i32 = 2370;
#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    a_al: Box<[f64]>,
    a_bl: Box<[f64]>,
    a_cl: Box<[f64]>,
    a_dl: Box<[f64]>,
    a_el: Box<[f64]>,
    a_fl: Box<[f64]>,
    a_gl: Box<[f64]>,
    a_hl: Box<[f64]>,
    a_il: Box<[f64]>,
    a_jl: Box<[f64]>,
    a_kl: Box<[f64]>,
    a_ll: Box<[f64]>,
    a_ml: [f64; 17],
    a_nl: Box<[f64]>,
    a_ol: [f64; 125],
    a_pl: Box<[f64]>,
    a_ar: Box<[f64]>,
    a_br: Box<[f64]>,
    a_cr: Box<[f64]>,
    a_dr: Box<[f64]>,
    a_er: Box<[f64]>,
    a_fr: Box<[f64]>,
    a_gr: Box<[f64]>,
    a_hr: Box<[f64]>,
    a_ir: Box<[f64]>,
    a_jr: Box<[f64]>,
    a_kr: Box<[f64]>,
    a_lr: Box<[f64]>,
    a_mr: [f64; 17],
    a_nr: Box<[f64]>,
    a_or: [f64; 125],
    a_pr: Box<[f64]>,
    feedback_al: f64,
    feedback_bl: f64,
    feedback_cl: f64,
    feedback_dl: f64,
    feedback_dr: f64,
    feedback_hr: f64,
    feedback_lr: f64,
    feedback_pr: f64,
    avg_al: f64,
    avg_bl: f64,
    avg_cl: f64,
    avg_dl: f64,
    avg_dr: f64,
    avg_hr: f64,
    avg_lr: f64,
    avg_pr: f64,
    last_ref_l: [f64; 7],
    last_ref_r: [f64; 7],
    count_al: i32,
    count_bl: i32,
    count_cl: i32,
    count_dl: i32,
    count_el: i32,
    count_fl: i32,
    count_gl: i32,
    count_hl: i32,
    count_il: i32,
    count_jl: i32,
    count_kl: i32,
    count_ll: i32,
    count_ml: i32,
    count_nl: i32,
    count_ol: i32,
    count_pl: i32,
    count_ar: i32,
    count_br: i32,
    count_cr: i32,
    count_dr: i32,
    count_er: i32,
    count_fr: i32,
    count_gr: i32,
    count_hr: i32,
    count_ir: i32,
    count_jr: i32,
    count_kr: i32,
    count_lr: i32,
    count_mr: i32,
    count_nr: i32,
    count_or: i32,
    count_pr: i32,
    cycle: i32,
    prev_mulch_al: f64,
    prev_mulch_ar: f64,
    tail_l: f64,
    tail_r: f64,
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
    prevcloudcoat: i32,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        Self {
            noise: crate::noise::Stereo::default(),
            a_al: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_al), 0.0, 355),
            a_bl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_bl), 0.0, 1715),
            a_cl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_cl), 0.0, 1615),
            a_dl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_dl), 0.0, 840),
            a_el: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_el), 0.0, 705),
            a_fl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_fl), 0.0, 1265),
            a_gl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_gl), 0.0, 1115),
            a_hl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_hl), 0.0, 1773),
            a_il: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_il), 0.0, 285),
            a_jl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_jl), 0.0, 2650),
            a_kl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_kl), 0.0, 1415),
            a_ll: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ll), 0.0, 1180),
            a_ml: [0.0; 17],
            a_nl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_nl), 0.0, 3115),
            a_ol: [0.0; 125],
            a_pl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_pl), 0.0, 2375),
            a_ar: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ar), 0.0, 355),
            a_br: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_br), 0.0, 1715),
            a_cr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_cr), 0.0, 1615),
            a_dr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_dr), 0.0, 840),
            a_er: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_er), 0.0, 705),
            a_fr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_fr), 0.0, 1265),
            a_gr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_gr), 0.0, 1115),
            a_hr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_hr), 0.0, 1773),
            a_ir: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ir), 0.0, 285),
            a_jr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_jr), 0.0, 2650),
            a_kr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_kr), 0.0, 1415),
            a_lr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_lr), 0.0, 1180),
            a_mr: [0.0; 17],
            a_nr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_nr), 0.0, 3115),
            a_or: [0.0; 125],
            a_pr: crate::buffer(old.map(|s| &mut s.a_pr), 0.0, 2375),
            feedback_al: 0.0,
            feedback_bl: 0.0,
            feedback_cl: 0.0,
            feedback_dl: 0.0,
            feedback_dr: 0.0,
            feedback_hr: 0.0,
            feedback_lr: 0.0,
            feedback_pr: 0.0,
            avg_al: 0.0,
            avg_bl: 0.0,
            avg_cl: 0.0,
            avg_dl: 0.0,
            avg_dr: 0.0,
            avg_hr: 0.0,
            avg_lr: 0.0,
            avg_pr: 0.0,
            last_ref_l: [0.0; 7],
            last_ref_r: [0.0; 7],
            count_al: 1,
            count_bl: 1,
            count_cl: 1,
            count_dl: 1,
            count_el: 1,
            count_fl: 1,
            count_gl: 1,
            count_hl: 1,
            count_il: 1,
            count_jl: 1,
            count_kl: 1,
            count_ll: 1,
            count_ml: 1,
            count_nl: 1,
            count_ol: 1,
            count_pl: 1,
            count_ar: 1,
            count_br: 1,
            count_cr: 1,
            count_dr: 1,
            count_er: 1,
            count_fr: 1,
            count_gr: 1,
            count_hr: 1,
            count_ir: 1,
            count_jr: 1,
            count_kr: 1,
            count_lr: 1,
            count_mr: 1,
            count_nr: 1,
            count_or: 1,
            count_pr: 1,
            cycle: 0,
            prev_mulch_al: 0.0,
            prev_mulch_ar: 0.0,
            tail_l: 0.0,
            tail_r: 0.0,
            short_a: 336,
            short_b: 1660,
            short_c: 386,
            short_d: 623,
            short_e: 693,
            short_f: 1079,
            short_g: 891,
            short_h: 1574,
            short_i: 24,
            short_j: 2641,
            short_k: 1239,
            short_l: 775,
            short_m: 11,
            short_n: 3104,
            short_o: 55,
            short_p: 2366,
            prevcloudcoat: -1,
        }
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
        let &[control_select, control_sustain, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut cycle_end: i32 = f64::floor(overallscale) as i32;
        cycle_end = cycle_end.clamp(1, 4);
        if self.cycle > cycle_end - 1 {
            self.cycle = cycle_end - 1;
        }
        let cloudcoat: i32 = (f64::from(control_select) * 16.999) as i32;
        if cloudcoat != self.prevcloudcoat {
            {
                let mut count: i32 = 0;
                while count < KSHORT_A + 2 {
                    self.a_al[count as usize] = 0.0;
                    self.a_ar[count as usize] = 0.0;
                    count += 1;
                }
            }
            {
                let mut count: i32 = 0;
                while count < KSHORT_B + 2 {
                    self.a_bl[count as usize] = 0.0;
                    self.a_br[count as usize] = 0.0;
                    count += 1;
                }
            }
            {
                let mut count: i32 = 0;
                while count < KSHORT_C + 2 {
                    self.a_cl[count as usize] = 0.0;
                    self.a_cr[count as usize] = 0.0;
                    count += 1;
                }
            }
            {
                let mut count: i32 = 0;
                while count < KSHORT_D + 2 {
                    self.a_dl[count as usize] = 0.0;
                    self.a_dr[count as usize] = 0.0;
                    count += 1;
                }
            }
            {
                let mut count: i32 = 0;
                while count < KSHORT_E + 2 {
                    self.a_el[count as usize] = 0.0;
                    self.a_er[count as usize] = 0.0;
                    count += 1;
                }
            }
            {
                let mut count: i32 = 0;
                while count < KSHORT_F + 2 {
                    self.a_fl[count as usize] = 0.0;
                    self.a_fr[count as usize] = 0.0;
                    count += 1;
                }
            }
            {
                let mut count: i32 = 0;
                while count < KSHORT_G + 2 {
                    self.a_gl[count as usize] = 0.0;
                    self.a_gr[count as usize] = 0.0;
                    count += 1;
                }
            }
            {
                let mut count: i32 = 0;
                while count < KSHORT_H + 2 {
                    self.a_hl[count as usize] = 0.0;
                    self.a_hr[count as usize] = 0.0;
                    count += 1;
                }
            }
            {
                let mut count: i32 = 0;
                while count < KSHORT_I + 2 {
                    self.a_il[count as usize] = 0.0;
                    self.a_ir[count as usize] = 0.0;
                    count += 1;
                }
            }
            {
                let mut count: i32 = 0;
                while count < KSHORT_J + 2 {
                    self.a_jl[count as usize] = 0.0;
                    self.a_jr[count as usize] = 0.0;
                    count += 1;
                }
            }
            {
                let mut count: i32 = 0;
                while count < KSHORT_K + 2 {
                    self.a_kl[count as usize] = 0.0;
                    self.a_kr[count as usize] = 0.0;
                    count += 1;
                }
            }
            {
                let mut count: i32 = 0;
                while count < KSHORT_L + 2 {
                    self.a_ll[count as usize] = 0.0;
                    self.a_lr[count as usize] = 0.0;
                    count += 1;
                }
            }
            {
                let mut count: i32 = 0;
                while count < KSHORT_M + 2 {
                    self.a_ml[count as usize] = 0.0;
                    self.a_mr[count as usize] = 0.0;
                    count += 1;
                }
            }
            {
                let mut count: i32 = 0;
                while count < KSHORT_N + 2 {
                    self.a_nl[count as usize] = 0.0;
                    self.a_nr[count as usize] = 0.0;
                    count += 1;
                }
            }
            {
                let mut count: i32 = 0;
                while count < KSHORT_O + 2 {
                    self.a_ol[count as usize] = 0.0;
                    self.a_or[count as usize] = 0.0;
                    count += 1;
                }
            }
            {
                let mut count: i32 = 0;
                while count < KSHORT_P + 2 {
                    self.a_pl[count as usize] = 0.0;
                    self.a_pr[count as usize] = 0.0;
                    count += 1;
                }
            }
            self.count_al = 1;
            self.count_bl = 1;
            self.count_cl = 1;
            self.count_dl = 1;
            self.count_el = 1;
            self.count_fl = 1;
            self.count_gl = 1;
            self.count_hl = 1;
            self.count_il = 1;
            self.count_jl = 1;
            self.count_kl = 1;
            self.count_ll = 1;
            self.count_ml = 1;
            self.count_nl = 1;
            self.count_ol = 1;
            self.count_pl = 1;
            self.count_ar = 1;
            self.count_br = 1;
            self.count_cr = 1;
            self.count_dr = 1;
            self.count_er = 1;
            self.count_fr = 1;
            self.count_gr = 1;
            self.count_hr = 1;
            self.count_ir = 1;
            self.count_jr = 1;
            self.count_kr = 1;
            self.count_lr = 1;
            self.count_mr = 1;
            self.count_nr = 1;
            self.count_or = 1;
            self.count_pr = 1;
            match cloudcoat {
                0 => {
                    self.short_a = 65;
                    self.short_b = 124;
                    self.short_c = 83;
                    self.short_d = 180;
                    self.short_e = 200;
                    self.short_f = 291;
                    self.short_g = 108;
                    self.short_h = 189;
                    self.short_i = 73;
                    self.short_j = 410;
                    self.short_k = 479;
                    self.short_l = 310;
                    self.short_m = 11;
                    self.short_n = 928;
                    self.short_o = 23;
                    self.short_p = 654;
                }
                1 => {
                    self.short_a = 114;
                    self.short_b = 205;
                    self.short_c = 498;
                    self.short_d = 195;
                    self.short_e = 205;
                    self.short_f = 318;
                    self.short_g = 143;
                    self.short_h = 254;
                    self.short_i = 64;
                    self.short_j = 721;
                    self.short_k = 512;
                    self.short_l = 324;
                    self.short_m = 11;
                    self.short_n = 782;
                    self.short_o = 26;
                    self.short_p = 394;
                }
                2 => {
                    self.short_a = 118;
                    self.short_b = 272;
                    self.short_c = 292;
                    self.short_d = 145;
                    self.short_e = 200;
                    self.short_f = 241;
                    self.short_g = 204;
                    self.short_h = 504;
                    self.short_i = 50;
                    self.short_j = 678;
                    self.short_k = 424;
                    self.short_l = 412;
                    self.short_m = 11;
                    self.short_n = 1124;
                    self.short_o = 47;
                    self.short_p = 766;
                }
                3 => {
                    self.short_a = 19;
                    self.short_b = 474;
                    self.short_c = 301;
                    self.short_d = 275;
                    self.short_e = 260;
                    self.short_f = 321;
                    self.short_g = 371;
                    self.short_h = 571;
                    self.short_i = 50;
                    self.short_j = 410;
                    self.short_k = 697;
                    self.short_l = 414;
                    self.short_m = 11;
                    self.short_n = 986;
                    self.short_o = 47;
                    self.short_p = 522;
                }
                4 => {
                    self.short_a = 112;
                    self.short_b = 387;
                    self.short_c = 452;
                    self.short_d = 289;
                    self.short_e = 173;
                    self.short_f = 476;
                    self.short_g = 321;
                    self.short_h = 593;
                    self.short_i = 73;
                    self.short_j = 343;
                    self.short_k = 829;
                    self.short_l = 91;
                    self.short_m = 11;
                    self.short_n = 1055;
                    self.short_o = 43;
                    self.short_p = 862;
                }
                5 => {
                    self.short_a = 60;
                    self.short_b = 368;
                    self.short_c = 295;
                    self.short_d = 272;
                    self.short_e = 210;
                    self.short_f = 284;
                    self.short_g = 326;
                    self.short_h = 830;
                    self.short_i = 125;
                    self.short_j = 236;
                    self.short_k = 737;
                    self.short_l = 486;
                    self.short_m = 11;
                    self.short_n = 1178;
                    self.short_o = 75;
                    self.short_p = 902;
                }
                6 => {
                    self.short_a = 73;
                    self.short_b = 311;
                    self.short_c = 472;
                    self.short_d = 251;
                    self.short_e = 134;
                    self.short_f = 509;
                    self.short_g = 393;
                    self.short_h = 591;
                    self.short_i = 124;
                    self.short_j = 1070;
                    self.short_k = 340;
                    self.short_l = 525;
                    self.short_m = 11;
                    self.short_n = 1367;
                    self.short_o = 75;
                    self.short_p = 816;
                }
                7 => {
                    self.short_a = 159;
                    self.short_b = 518;
                    self.short_c = 514;
                    self.short_d = 165;
                    self.short_e = 275;
                    self.short_f = 494;
                    self.short_g = 296;
                    self.short_h = 667;
                    self.short_i = 75;
                    self.short_j = 1101;
                    self.short_k = 116;
                    self.short_l = 414;
                    self.short_m = 11;
                    self.short_n = 1261;
                    self.short_o = 79;
                    self.short_p = 998;
                }
                8 => {
                    self.short_a = 41;
                    self.short_b = 741;
                    self.short_c = 274;
                    self.short_d = 59;
                    self.short_e = 306;
                    self.short_f = 332;
                    self.short_g = 291;
                    self.short_h = 767;
                    self.short_i = 42;
                    self.short_j = 881;
                    self.short_k = 959;
                    self.short_l = 422;
                    self.short_m = 11;
                    self.short_n = 1237;
                    self.short_o = 45;
                    self.short_p = 958;
                }
                9 => {
                    self.short_a = 251;
                    self.short_b = 437;
                    self.short_c = 783;
                    self.short_d = 189;
                    self.short_e = 130;
                    self.short_f = 272;
                    self.short_g = 244;
                    self.short_h = 761;
                    self.short_i = 128;
                    self.short_j = 1190;
                    self.short_k = 320;
                    self.short_l = 491;
                    self.short_m = 11;
                    self.short_n = 1409;
                    self.short_o = 58;
                    self.short_p = 455;
                }
                10 => {
                    self.short_a = 316;
                    self.short_b = 510;
                    self.short_c = 1087;
                    self.short_d = 349;
                    self.short_e = 359;
                    self.short_f = 74;
                    self.short_g = 79;
                    self.short_h = 1269;
                    self.short_i = 34;
                    self.short_j = 693;
                    self.short_k = 749;
                    self.short_l = 511;
                    self.short_m = 11;
                    self.short_n = 1751;
                    self.short_o = 93;
                    self.short_p = 403;
                }
                11 => {
                    self.short_a = 254;
                    self.short_b = 651;
                    self.short_c = 845;
                    self.short_d = 316;
                    self.short_e = 373;
                    self.short_f = 267;
                    self.short_g = 182;
                    self.short_h = 857;
                    self.short_i = 215;
                    self.short_j = 1535;
                    self.short_k = 1127;
                    self.short_l = 315;
                    self.short_m = 11;
                    self.short_n = 1649;
                    self.short_o = 97;
                    self.short_p = 829;
                }
                12 => {
                    self.short_a = 113;
                    self.short_b = 101;
                    self.short_c = 673;
                    self.short_d = 357;
                    self.short_e = 340;
                    self.short_f = 229;
                    self.short_g = 278;
                    self.short_h = 1008;
                    self.short_i = 265;
                    self.short_j = 1890;
                    self.short_k = 155;
                    self.short_l = 267;
                    self.short_m = 11;
                    self.short_n = 2233;
                    self.short_o = 116;
                    self.short_p = 600;
                }
                13 => {
                    self.short_a = 218;
                    self.short_b = 1058;
                    self.short_c = 862;
                    self.short_d = 505;
                    self.short_e = 297;
                    self.short_f = 580;
                    self.short_g = 532;
                    self.short_h = 1387;
                    self.short_i = 120;
                    self.short_j = 576;
                    self.short_k = 1409;
                    self.short_l = 473;
                    self.short_m = 11;
                    self.short_n = 1991;
                    self.short_o = 76;
                    self.short_p = 685;
                }
                14 => {
                    self.short_a = 78;
                    self.short_b = 760;
                    self.short_c = 982;
                    self.short_d = 528;
                    self.short_e = 445;
                    self.short_f = 1128;
                    self.short_g = 130;
                    self.short_h = 708;
                    self.short_i = 22;
                    self.short_j = 2144;
                    self.short_k = 354;
                    self.short_l = 1169;
                    self.short_m = 11;
                    self.short_n = 2782;
                    self.short_o = 58;
                    self.short_p = 1515;
                }
                15 => {
                    self.short_a = 330;
                    self.short_b = 107;
                    self.short_c = 1110;
                    self.short_d = 371;
                    self.short_e = 620;
                    self.short_f = 143;
                    self.short_g = 1014;
                    self.short_h = 1763;
                    self.short_i = 184;
                    self.short_j = 2068;
                    self.short_k = 1406;
                    self.short_l = 595;
                    self.short_m = 11;
                    self.short_n = 2639;
                    self.short_o = 33;
                    self.short_p = 1594;
                }
                _ => {
                    self.short_a = 336;
                    self.short_b = 1660;
                    self.short_c = 386;
                    self.short_d = 623;
                    self.short_e = 693;
                    self.short_f = 1079;
                    self.short_g = 891;
                    self.short_h = 1574;
                    self.short_i = 24;
                    self.short_j = 2641;
                    self.short_k = 1239;
                    self.short_l = 775;
                    self.short_m = 11;
                    self.short_n = 3104;
                    self.short_o = 55;
                    self.short_p = 2366;
                }
            }
            self.prevcloudcoat = cloudcoat;
        }
        let mut gaintrim: f64 = 1.0 - f64::powf(1.0 - f64::from(control_sustain), 2.0);
        let sustain: f64 = gaintrim * 0.086;
        gaintrim = 1.1 - gaintrim;
        let mut wet = f64::from(control_dry_wet) * 2.0;
        let mut dry: f64 = 2.0 - wet;
        wet = wet.clamp(0.0, 1.0);
        dry = dry.clamp(0.0, 1.0);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut dry_sample_l: f64 = input_sample_l;
            let mut dry_sample_r: f64 = input_sample_r;
            input_sample_l /= gaintrim;
            input_sample_r /= gaintrim;
            self.cycle += 1;
            if self.cycle == cycle_end {
                let mut out_al: f64 = input_sample_l
                    - self.a_al[(self.count_al + 1
                        - (if self.count_al + 1 > self.short_a {
                            self.short_a + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut out_bl: f64 = input_sample_l
                    - self.a_bl[(self.count_bl + 1
                        - (if self.count_bl + 1 > self.short_b {
                            self.short_b + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut out_cl: f64 = input_sample_l
                    - self.a_cl[(self.count_cl + 1
                        - (if self.count_cl + 1 > self.short_c {
                            self.short_c + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut out_dl: f64 = input_sample_l
                    - self.a_dl[(self.count_dl + 1
                        - (if self.count_dl + 1 > self.short_d {
                            self.short_d + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut out_dr: f64 = input_sample_r
                    - self.a_dr[(self.count_dr + 1
                        - (if self.count_dr + 1 > self.short_d {
                            self.short_d + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut out_hr: f64 = input_sample_r
                    - self.a_hr[(self.count_hr + 1
                        - (if self.count_hr + 1 > self.short_h {
                            self.short_h + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut out_lr: f64 = input_sample_r
                    - self.a_lr[(self.count_lr + 1
                        - (if self.count_lr + 1 > self.short_l {
                            self.short_l + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut out_pr: f64 = input_sample_r
                    - self.a_pr[(self.count_pr + 1
                        - (if self.count_pr + 1 > self.short_p {
                            self.short_p + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                out_al += self.feedback_al * (sustain * f64::abs(f64::sin(self.feedback_bl)));
                out_bl += self.feedback_bl * (sustain * f64::abs(f64::sin(self.feedback_cl)));
                out_cl += self.feedback_cl * (sustain * f64::abs(f64::sin(self.feedback_dl)));
                out_dl += self.feedback_dl * (sustain * f64::abs(f64::sin(self.feedback_al)));
                out_dr += self.feedback_dr * (sustain * f64::abs(f64::sin(self.feedback_hr)));
                out_hr += self.feedback_hr * (sustain * f64::abs(f64::sin(self.feedback_lr)));
                out_lr += self.feedback_lr * (sustain * f64::abs(f64::sin(self.feedback_pr)));
                out_pr += self.feedback_pr * (sustain * f64::abs(f64::sin(self.feedback_dr)));
                self.a_al[self.count_al as usize] = out_al;
                out_al *= 0.6180339887498949;
                self.a_bl[self.count_bl as usize] = out_bl;
                out_bl *= 0.6180339887498949;
                self.a_cl[self.count_cl as usize] = out_cl;
                out_cl *= 0.6180339887498949;
                self.a_dl[self.count_dl as usize] = out_dl;
                out_dl *= 0.6180339887498949;
                self.a_dr[self.count_dr as usize] = out_dr;
                out_dr *= 0.6180339887498949;
                self.a_hr[self.count_hr as usize] = out_hr;
                out_hr *= 0.6180339887498949;
                self.a_lr[self.count_lr as usize] = out_lr;
                out_lr *= 0.6180339887498949;
                self.a_pr[self.count_pr as usize] = out_pr;
                out_pr *= 0.6180339887498949;
                self.count_al += 1;
                if self.count_al < 0 || self.count_al > self.short_a {
                    self.count_al = 0;
                }
                self.count_bl += 1;
                if self.count_bl < 0 || self.count_bl > self.short_b {
                    self.count_bl = 0;
                }
                self.count_cl += 1;
                if self.count_cl < 0 || self.count_cl > self.short_c {
                    self.count_cl = 0;
                }
                self.count_dl += 1;
                if self.count_dl < 0 || self.count_dl > self.short_d {
                    self.count_dl = 0;
                }
                self.count_dr += 1;
                if self.count_dr < 0 || self.count_dr > self.short_d {
                    self.count_dr = 0;
                }
                self.count_hr += 1;
                if self.count_hr < 0 || self.count_hr > self.short_h {
                    self.count_hr = 0;
                }
                self.count_lr += 1;
                if self.count_lr < 0 || self.count_lr > self.short_l {
                    self.count_lr = 0;
                }
                self.count_pr += 1;
                if self.count_pr < 0 || self.count_pr > self.short_p {
                    self.count_pr = 0;
                }
                out_al += self.a_al[(self.count_al
                    - (if self.count_al > self.short_a {
                        self.short_a + 1
                    } else {
                        0
                    })) as usize];
                out_bl += self.a_bl[(self.count_bl
                    - (if self.count_bl > self.short_b {
                        self.short_b + 1
                    } else {
                        0
                    })) as usize];
                out_cl += self.a_cl[(self.count_cl
                    - (if self.count_cl > self.short_c {
                        self.short_c + 1
                    } else {
                        0
                    })) as usize];
                out_dl += self.a_dl[(self.count_dl
                    - (if self.count_dl > self.short_d {
                        self.short_d + 1
                    } else {
                        0
                    })) as usize];
                out_dr += self.a_dr[(self.count_dr
                    - (if self.count_dr > self.short_d {
                        self.short_d + 1
                    } else {
                        0
                    })) as usize];
                out_hr += self.a_hr[(self.count_hr
                    - (if self.count_hr > self.short_h {
                        self.short_h + 1
                    } else {
                        0
                    })) as usize];
                out_lr += self.a_lr[(self.count_lr
                    - (if self.count_lr > self.short_l {
                        self.short_l + 1
                    } else {
                        0
                    })) as usize];
                out_pr += self.a_pr[(self.count_pr
                    - (if self.count_pr > self.short_p {
                        self.short_p + 1
                    } else {
                        0
                    })) as usize];
                let mut out_el: f64 = out_al
                    - (out_bl + out_cl + out_dl)
                    - self.a_el[(self.count_el + 1
                        - (if self.count_el + 1 > self.short_e {
                            self.short_e + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut out_fl: f64 = out_bl
                    - (out_al + out_cl + out_dl)
                    - self.a_fl[(self.count_fl + 1
                        - (if self.count_fl + 1 > self.short_f {
                            self.short_f + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut out_gl: f64 = out_cl
                    - (out_al + out_bl + out_dl)
                    - self.a_gl[(self.count_gl + 1
                        - (if self.count_gl + 1 > self.short_g {
                            self.short_g + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut out_hl: f64 = out_dl
                    - (out_al + out_bl + out_cl)
                    - self.a_hl[(self.count_hl + 1
                        - (if self.count_hl + 1 > self.short_h {
                            self.short_h + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut out_cr: f64 = out_dr
                    - (out_hr + out_lr + out_pr)
                    - self.a_cr[(self.count_cr + 1
                        - (if self.count_cr + 1 > self.short_c {
                            self.short_c + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut out_gr: f64 = out_hr
                    - (out_dr + out_lr + out_pr)
                    - self.a_gr[(self.count_gr + 1
                        - (if self.count_gr + 1 > self.short_g {
                            self.short_g + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut out_kr: f64 = out_lr
                    - (out_dr + out_hr + out_pr)
                    - self.a_kr[(self.count_kr + 1
                        - (if self.count_kr + 1 > self.short_k {
                            self.short_k + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut out_or: f64 = out_pr
                    - (out_dr + out_hr + out_lr)
                    - self.a_or[(self.count_or + 1
                        - (if self.count_or + 1 > self.short_o {
                            self.short_o + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                self.a_el[self.count_el as usize] = out_el;
                out_el *= 0.6180339887498949;
                self.a_fl[self.count_fl as usize] = out_fl;
                out_fl *= 0.6180339887498949;
                self.a_gl[self.count_gl as usize] = out_gl;
                out_gl *= 0.6180339887498949;
                self.a_hl[self.count_hl as usize] = out_hl;
                out_hl *= 0.6180339887498949;
                self.a_cr[self.count_cr as usize] = out_cr;
                out_cr *= 0.6180339887498949;
                self.a_gr[self.count_gr as usize] = out_gr;
                out_gr *= 0.6180339887498949;
                self.a_kr[self.count_kr as usize] = out_kr;
                out_kr *= 0.6180339887498949;
                self.a_or[self.count_or as usize] = out_or;
                out_or *= 0.6180339887498949;
                self.count_el += 1;
                if self.count_el < 0 || self.count_el > self.short_e {
                    self.count_el = 0;
                }
                self.count_fl += 1;
                if self.count_fl < 0 || self.count_fl > self.short_f {
                    self.count_fl = 0;
                }
                self.count_gl += 1;
                if self.count_gl < 0 || self.count_gl > self.short_g {
                    self.count_gl = 0;
                }
                self.count_hl += 1;
                if self.count_hl < 0 || self.count_hl > self.short_h {
                    self.count_hl = 0;
                }
                self.count_cr += 1;
                if self.count_cr < 0 || self.count_cr > self.short_c {
                    self.count_cr = 0;
                }
                self.count_gr += 1;
                if self.count_gr < 0 || self.count_gr > self.short_g {
                    self.count_gr = 0;
                }
                self.count_kr += 1;
                if self.count_kr < 0 || self.count_kr > self.short_k {
                    self.count_kr = 0;
                }
                self.count_or += 1;
                if self.count_or < 0 || self.count_or > self.short_o {
                    self.count_or = 0;
                }
                out_el += self.a_el[(self.count_el
                    - (if self.count_el > self.short_e {
                        self.short_e + 1
                    } else {
                        0
                    })) as usize];
                out_fl += self.a_fl[(self.count_fl
                    - (if self.count_fl > self.short_f {
                        self.short_f + 1
                    } else {
                        0
                    })) as usize];
                out_gl += self.a_gl[(self.count_gl
                    - (if self.count_gl > self.short_g {
                        self.short_g + 1
                    } else {
                        0
                    })) as usize];
                out_hl += self.a_hl[(self.count_hl
                    - (if self.count_hl > self.short_h {
                        self.short_h + 1
                    } else {
                        0
                    })) as usize];
                out_cr += self.a_cr[(self.count_cr
                    - (if self.count_cr > self.short_c {
                        self.short_c + 1
                    } else {
                        0
                    })) as usize];
                out_gr += self.a_gr[(self.count_gr
                    - (if self.count_gr > self.short_g {
                        self.short_g + 1
                    } else {
                        0
                    })) as usize];
                out_kr += self.a_kr[(self.count_kr
                    - (if self.count_kr > self.short_k {
                        self.short_k + 1
                    } else {
                        0
                    })) as usize];
                out_or += self.a_or[(self.count_or
                    - (if self.count_or > self.short_o {
                        self.short_o + 1
                    } else {
                        0
                    })) as usize];
                let mut out_il: f64 = out_el
                    - (out_fl + out_gl + out_hl)
                    - self.a_il[(self.count_il + 1
                        - (if self.count_il + 1 > self.short_i {
                            self.short_i + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut out_jl: f64 = out_fl
                    - (out_el + out_gl + out_hl)
                    - self.a_jl[(self.count_jl + 1
                        - (if self.count_jl + 1 > self.short_j {
                            self.short_j + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut out_kl: f64 = out_gl
                    - (out_el + out_fl + out_hl)
                    - self.a_kl[(self.count_kl + 1
                        - (if self.count_kl + 1 > self.short_k {
                            self.short_k + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut out_ll: f64 = out_hl
                    - (out_el + out_fl + out_gl)
                    - self.a_ll[(self.count_ll + 1
                        - (if self.count_ll + 1 > self.short_l {
                            self.short_l + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut out_br: f64 = out_cr
                    - (out_gr + out_kr + out_or)
                    - self.a_br[(self.count_br + 1
                        - (if self.count_br + 1 > self.short_b {
                            self.short_b + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut out_fr: f64 = out_gr
                    - (out_cr + out_kr + out_or)
                    - self.a_fr[(self.count_fr + 1
                        - (if self.count_fr + 1 > self.short_f {
                            self.short_f + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut out_jr: f64 = out_kr
                    - (out_cr + out_gr + out_or)
                    - self.a_jr[(self.count_jr + 1
                        - (if self.count_jr + 1 > self.short_j {
                            self.short_j + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut out_nr: f64 = out_or
                    - (out_cr + out_gr + out_kr)
                    - self.a_nr[(self.count_nr + 1
                        - (if self.count_nr + 1 > self.short_n {
                            self.short_n + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                self.a_il[self.count_il as usize] = out_il;
                out_il *= 0.6180339887498949;
                self.a_jl[self.count_jl as usize] = out_jl;
                out_jl *= 0.6180339887498949;
                self.a_kl[self.count_kl as usize] = out_kl;
                out_kl *= 0.6180339887498949;
                self.a_ll[self.count_ll as usize] = out_ll;
                out_ll *= 0.6180339887498949;
                self.a_br[self.count_br as usize] = out_br;
                out_br *= 0.6180339887498949;
                self.a_fr[self.count_fr as usize] = out_fr;
                out_fr *= 0.6180339887498949;
                self.a_jr[self.count_jr as usize] = out_jr;
                out_jr *= 0.6180339887498949;
                self.a_nr[self.count_nr as usize] = out_nr;
                out_nr *= 0.6180339887498949;
                self.count_il += 1;
                if self.count_il < 0 || self.count_il > self.short_i {
                    self.count_il = 0;
                }
                self.count_jl += 1;
                if self.count_jl < 0 || self.count_jl > self.short_j {
                    self.count_jl = 0;
                }
                self.count_kl += 1;
                if self.count_kl < 0 || self.count_kl > self.short_k {
                    self.count_kl = 0;
                }
                self.count_ll += 1;
                if self.count_ll < 0 || self.count_ll > self.short_l {
                    self.count_ll = 0;
                }
                self.count_br += 1;
                if self.count_br < 0 || self.count_br > self.short_b {
                    self.count_br = 0;
                }
                self.count_fr += 1;
                if self.count_fr < 0 || self.count_fr > self.short_f {
                    self.count_fr = 0;
                }
                self.count_jr += 1;
                if self.count_jr < 0 || self.count_jr > self.short_j {
                    self.count_jr = 0;
                }
                self.count_nr += 1;
                if self.count_nr < 0 || self.count_nr > self.short_n {
                    self.count_nr = 0;
                }
                out_il += self.a_il[(self.count_il
                    - (if self.count_il > self.short_i {
                        self.short_i + 1
                    } else {
                        0
                    })) as usize];
                out_jl += self.a_jl[(self.count_jl
                    - (if self.count_jl > self.short_j {
                        self.short_j + 1
                    } else {
                        0
                    })) as usize];
                out_kl += self.a_kl[(self.count_kl
                    - (if self.count_kl > self.short_k {
                        self.short_k + 1
                    } else {
                        0
                    })) as usize];
                out_ll += self.a_ll[(self.count_ll
                    - (if self.count_ll > self.short_l {
                        self.short_l + 1
                    } else {
                        0
                    })) as usize];
                out_br += self.a_br[(self.count_br
                    - (if self.count_br > self.short_b {
                        self.short_b + 1
                    } else {
                        0
                    })) as usize];
                out_fr += self.a_fr[(self.count_fr
                    - (if self.count_fr > self.short_f {
                        self.short_f + 1
                    } else {
                        0
                    })) as usize];
                out_jr += self.a_jr[(self.count_jr
                    - (if self.count_jr > self.short_j {
                        self.short_j + 1
                    } else {
                        0
                    })) as usize];
                out_nr += self.a_nr[(self.count_nr
                    - (if self.count_nr > self.short_n {
                        self.short_n + 1
                    } else {
                        0
                    })) as usize];
                let mut out_ml: f64 = out_il
                    - (out_jl + out_kl + out_ll)
                    - self.a_ml[(self.count_ml + 1
                        - (if self.count_ml + 1 > self.short_m {
                            self.short_m + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut out_nl: f64 = out_jl
                    - (out_il + out_kl + out_ll)
                    - self.a_nl[(self.count_nl + 1
                        - (if self.count_nl + 1 > self.short_n {
                            self.short_n + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut out_ol: f64 = out_kl
                    - (out_il + out_jl + out_ll)
                    - self.a_ol[(self.count_ol + 1
                        - (if self.count_ol + 1 > self.short_o {
                            self.short_o + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut out_pl: f64 = out_ll
                    - (out_il + out_jl + out_kl)
                    - self.a_pl[(self.count_pl + 1
                        - (if self.count_pl + 1 > self.short_p {
                            self.short_p + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut out_ar: f64 = out_br
                    - (out_fr + out_jr + out_nr)
                    - self.a_ar[(self.count_ar + 1
                        - (if self.count_ar + 1 > self.short_a {
                            self.short_a + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut out_er: f64 = out_fr
                    - (out_br + out_jr + out_nr)
                    - self.a_er[(self.count_er + 1
                        - (if self.count_er + 1 > self.short_e {
                            self.short_e + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut out_ir: f64 = out_jr
                    - (out_br + out_fr + out_nr)
                    - self.a_ir[(self.count_ir + 1
                        - (if self.count_ir + 1 > self.short_i {
                            self.short_i + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut out_mr: f64 = out_nr
                    - (out_br + out_fr + out_jr)
                    - self.a_mr[(self.count_mr + 1
                        - (if self.count_mr + 1 > self.short_m {
                            self.short_m + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                self.a_ml[self.count_ml as usize] = out_ml;
                out_ml *= 0.6180339887498949;
                self.a_nl[self.count_nl as usize] = out_nl;
                out_nl *= 0.6180339887498949;
                self.a_ol[self.count_ol as usize] = out_ol;
                out_ol *= 0.6180339887498949;
                self.a_pl[self.count_pl as usize] = out_pl;
                out_pl *= 0.6180339887498949;
                self.a_ar[self.count_ar as usize] = out_ar;
                out_ar *= 0.6180339887498949;
                self.a_er[self.count_er as usize] = out_er;
                out_er *= 0.6180339887498949;
                self.a_ir[self.count_ir as usize] = out_ir;
                out_ir *= 0.6180339887498949;
                self.a_mr[self.count_mr as usize] = out_mr;
                out_mr *= 0.6180339887498949;
                self.count_ml += 1;
                if self.count_ml < 0 || self.count_ml > self.short_m {
                    self.count_ml = 0;
                }
                self.count_nl += 1;
                if self.count_nl < 0 || self.count_nl > self.short_n {
                    self.count_nl = 0;
                }
                self.count_ol += 1;
                if self.count_ol < 0 || self.count_ol > self.short_o {
                    self.count_ol = 0;
                }
                self.count_pl += 1;
                if self.count_pl < 0 || self.count_pl > self.short_p {
                    self.count_pl = 0;
                }
                self.count_ar += 1;
                if self.count_ar < 0 || self.count_ar > self.short_a {
                    self.count_ar = 0;
                }
                self.count_er += 1;
                if self.count_er < 0 || self.count_er > self.short_e {
                    self.count_er = 0;
                }
                self.count_ir += 1;
                if self.count_ir < 0 || self.count_ir > self.short_i {
                    self.count_ir = 0;
                }
                self.count_mr += 1;
                if self.count_mr < 0 || self.count_mr > self.short_m {
                    self.count_mr = 0;
                }
                out_ml += self.a_ml[(self.count_ml
                    - (if self.count_ml > self.short_m {
                        self.short_m + 1
                    } else {
                        0
                    })) as usize];
                out_nl += self.a_nl[(self.count_nl
                    - (if self.count_nl > self.short_n {
                        self.short_n + 1
                    } else {
                        0
                    })) as usize];
                out_ol += self.a_ol[(self.count_ol
                    - (if self.count_ol > self.short_o {
                        self.short_o + 1
                    } else {
                        0
                    })) as usize];
                out_pl += self.a_pl[(self.count_pl
                    - (if self.count_pl > self.short_p {
                        self.short_p + 1
                    } else {
                        0
                    })) as usize];
                out_ar += self.a_ar[(self.count_ar
                    - (if self.count_ar > self.short_a {
                        self.short_a + 1
                    } else {
                        0
                    })) as usize];
                out_er += self.a_er[(self.count_er
                    - (if self.count_er > self.short_e {
                        self.short_e + 1
                    } else {
                        0
                    })) as usize];
                out_ir += self.a_ir[(self.count_ir
                    - (if self.count_ir > self.short_i {
                        self.short_i + 1
                    } else {
                        0
                    })) as usize];
                out_mr += self.a_mr[(self.count_mr
                    - (if self.count_mr > self.short_m {
                        self.short_m + 1
                    } else {
                        0
                    })) as usize];
                let mut out_sample: f64 = (out_ml + out_ml + out_ml + self.prev_mulch_al) * 0.25;
                self.prev_mulch_al = out_ml;
                out_ml = out_sample;
                out_sample = (out_ar + out_ar + out_ar + self.prev_mulch_ar) * 0.25;
                self.prev_mulch_ar = out_ar;
                out_ar = out_sample;
                self.feedback_al = out_ml - (out_nl + out_ol + out_pl);
                self.feedback_dr = out_ar - (out_er + out_ir + out_mr);
                self.feedback_bl = out_nl - (out_ml + out_ol + out_pl);
                self.feedback_hr = out_er - (out_ar + out_ir + out_mr);
                self.feedback_cl = out_ol - (out_ml + out_nl + out_pl);
                self.feedback_lr = out_ir - (out_ar + out_er + out_mr);
                self.feedback_dl = out_pl - (out_ml + out_nl + out_ol);
                self.feedback_pr = out_mr - (out_ar + out_er + out_ir);
                out_sample = (self.feedback_al + self.avg_al) * 0.5;
                self.avg_al = self.feedback_al;
                self.feedback_al = out_sample;
                out_sample = (self.feedback_bl + self.avg_bl) * 0.5;
                self.avg_bl = self.feedback_bl;
                self.feedback_bl = out_sample;
                out_sample = (self.feedback_cl + self.avg_cl) * 0.5;
                self.avg_cl = self.feedback_cl;
                self.feedback_cl = out_sample;
                out_sample = (self.feedback_dl + self.avg_dl) * 0.5;
                self.avg_dl = self.feedback_dl;
                self.feedback_dl = out_sample;
                out_sample = (self.feedback_dr + self.avg_dr) * 0.5;
                self.avg_dr = self.feedback_dr;
                self.feedback_dr = out_sample;
                out_sample = (self.feedback_hr + self.avg_hr) * 0.5;
                self.avg_hr = self.feedback_hr;
                self.feedback_hr = out_sample;
                out_sample = (self.feedback_lr + self.avg_lr) * 0.5;
                self.avg_lr = self.feedback_lr;
                self.feedback_lr = out_sample;
                out_sample = (self.feedback_pr + self.avg_pr) * 0.5;
                self.avg_pr = self.feedback_pr;
                self.feedback_pr = out_sample;
                input_sample_l = (out_ml + out_nl + out_ol + out_pl) / 8.0;
                input_sample_r = (out_ar + out_er + out_ir + out_mr) / 8.0;
                input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                if cycle_end == 4 {
                    self.last_ref_l[0] = self.last_ref_l[4];
                    self.last_ref_l[2] = (self.last_ref_l[0] + input_sample_l) / 2.0;
                    self.last_ref_l[1] = (self.last_ref_l[0] + self.last_ref_l[2]) / 2.0;
                    self.last_ref_l[3] = (self.last_ref_l[2] + input_sample_l) / 2.0;
                    self.last_ref_l[4] = input_sample_l;
                    self.last_ref_r[0] = self.last_ref_r[4];
                    self.last_ref_r[2] = (self.last_ref_r[0] + input_sample_r) / 2.0;
                    self.last_ref_r[1] = (self.last_ref_r[0] + self.last_ref_r[2]) / 2.0;
                    self.last_ref_r[3] = (self.last_ref_r[2] + input_sample_r) / 2.0;
                    self.last_ref_r[4] = input_sample_r;
                }
                if cycle_end == 3 {
                    self.last_ref_l[0] = self.last_ref_l[3];
                    self.last_ref_l[2] =
                        (self.last_ref_l[0] + self.last_ref_l[0] + input_sample_l) / 3.0;
                    self.last_ref_l[1] =
                        (self.last_ref_l[0] + input_sample_l + input_sample_l) / 3.0;
                    self.last_ref_l[3] = input_sample_l;
                    self.last_ref_r[0] = self.last_ref_r[3];
                    self.last_ref_r[2] =
                        (self.last_ref_r[0] + self.last_ref_r[0] + input_sample_r) / 3.0;
                    self.last_ref_r[1] =
                        (self.last_ref_r[0] + input_sample_r + input_sample_r) / 3.0;
                    self.last_ref_r[3] = input_sample_r;
                }
                if cycle_end == 2 {
                    self.last_ref_l[0] = self.last_ref_l[2];
                    self.last_ref_l[1] = (self.last_ref_l[0] + input_sample_l) / 2.0;
                    self.last_ref_l[2] = input_sample_l;
                    self.last_ref_r[0] = self.last_ref_r[2];
                    self.last_ref_r[1] = (self.last_ref_r[0] + input_sample_r) / 2.0;
                    self.last_ref_r[2] = input_sample_r;
                }
                if cycle_end == 1 {
                    self.last_ref_l[0] = input_sample_l;
                    self.last_ref_r[0] = input_sample_r;
                }
                self.cycle = 0;
                input_sample_l = self.last_ref_l[self.cycle as usize];
                input_sample_r = self.last_ref_r[self.cycle as usize];
            } else {
                input_sample_l = self.last_ref_l[self.cycle as usize];
                input_sample_r = self.last_ref_r[self.cycle as usize];
            }
            if cycle_end > 1 {
                let mut out_sample: f64 = (input_sample_l + self.tail_l) * 0.5;
                self.tail_l = input_sample_l;
                input_sample_l = out_sample;
                out_sample = (input_sample_r + self.tail_r) * 0.5;
                self.tail_r = input_sample_r;
                input_sample_r = out_sample;
            }
            input_sample_l *= f64::sqrt(gaintrim);
            input_sample_r *= f64::sqrt(gaintrim);
            if wet < 1.0 {
                input_sample_l *= wet;
                input_sample_r *= wet;
            }
            if dry < 1.0 {
                dry_sample_l *= dry;
                dry_sample_r *= dry;
            }
            input_sample_l += dry_sample_l;
            input_sample_r += dry_sample_r;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
