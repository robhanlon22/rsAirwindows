//! kCathedral2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("kCathedral2", "rskcti", &[Parameter::new("Wetness", 1.0)]);

const PREDELAY: i32 = 1014;
const VLFPREDELAY: i32 = 11000;
const SHORT_A: i32 = 78;
const SHORT_B: i32 = 760;
const SHORT_C: i32 = 982;
const SHORT_D: i32 = 528;
const SHORT_E: i32 = 445;
const SHORT_F: i32 = 1128;
const SHORT_G: i32 = 130;
const SHORT_H: i32 = 708;
const SHORT_I: i32 = 22;
const SHORT_J: i32 = 2144;
const SHORT_K: i32 = 354;
const SHORT_L: i32 = 1169;
const SHORT_M: i32 = 11;
const SHORT_N: i32 = 2782;
const SHORT_O: i32 = 58;
const SHORT_P: i32 = 1515;
const DELAY_A: i32 = 871;
const DELAY_B: i32 = 1037;
const DELAY_C: i32 = 1205;
const DELAY_D: i32 = 297;
const DELAY_E: i32 = 467;
const DELAY_F: i32 = 884;
const DELAY_G: i32 = 173;
const DELAY_H: i32 = 1456;
const DELAY_I: i32 = 799;
const DELAY_J: i32 = 361;
const DELAY_K: i32 = 1432;
const DELAY_L: i32 = 338;
const DELAY_M: i32 = 186;
const DELAY_N: i32 = 1408;
const DELAY_O: i32 = 1014;
const DELAY_P: i32 = 23;
const DELAY_Q: i32 = 807;
const DELAY_R: i32 = 501;
const DELAY_S: i32 = 1468;
const DELAY_T: i32 = 1102;
const DELAY_U: i32 = 11;
const DELAY_V: i32 = 1119;
const DELAY_W: i32 = 1315;
const DELAY_X: i32 = 94;
const DELAY_Y: i32 = 1270;
#[derive(Debug)]
struct State {
    gain_out_l: f64,
    gain_out_r: f64,
    e_al: [f64; 83],
    e_bl: Box<[f64]>,
    e_cl: Box<[f64]>,
    e_dl: Box<[f64]>,
    e_el: Box<[f64]>,
    e_fl: Box<[f64]>,
    e_gl: Box<[f64]>,
    e_hl: Box<[f64]>,
    e_il: [f64; 27],
    e_jl: Box<[f64]>,
    e_kl: Box<[f64]>,
    e_ll: Box<[f64]>,
    e_ml: [f64; 16],
    e_nl: Box<[f64]>,
    e_ol: [f64; 63],
    e_pl: Box<[f64]>,
    e_ar: [f64; 83],
    e_br: Box<[f64]>,
    e_cr: Box<[f64]>,
    e_dr: Box<[f64]>,
    e_er: Box<[f64]>,
    e_fr: Box<[f64]>,
    e_gr: Box<[f64]>,
    e_hr: Box<[f64]>,
    e_ir: [f64; 27],
    e_jr: Box<[f64]>,
    e_kr: Box<[f64]>,
    e_lr: Box<[f64]>,
    e_mr: [f64; 16],
    e_nr: Box<[f64]>,
    e_or: [f64; 63],
    e_pr: Box<[f64]>,
    short_al: i32,
    short_bl: i32,
    short_cl: i32,
    short_dl: i32,
    short_el: i32,
    short_fl: i32,
    short_gl: i32,
    short_hl: i32,
    short_il: i32,
    short_jl: i32,
    short_kl: i32,
    short_ll: i32,
    short_ml: i32,
    short_nl: i32,
    short_ol: i32,
    short_pl: i32,
    short_ar: i32,
    short_br: i32,
    short_cr: i32,
    short_dr: i32,
    short_er: i32,
    short_fr: i32,
    short_gr: i32,
    short_hr: i32,
    short_ir: i32,
    short_jr: i32,
    short_kr: i32,
    short_lr: i32,
    short_mr: i32,
    short_nr: i32,
    short_or: i32,
    short_pr: i32,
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
    a_ml: Box<[f64]>,
    a_nl: Box<[f64]>,
    a_ol: Box<[f64]>,
    a_pl: [f64; 28],
    a_ql: Box<[f64]>,
    a_rl: Box<[f64]>,
    a_sl: Box<[f64]>,
    a_tl: Box<[f64]>,
    a_ul: [f64; 16],
    a_vl: Box<[f64]>,
    a_wl: Box<[f64]>,
    a_xl: [f64; 99],
    a_yl: Box<[f64]>,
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
    a_mr: Box<[f64]>,
    a_nr: Box<[f64]>,
    a_or: Box<[f64]>,
    a_pr: [f64; 28],
    a_qr: Box<[f64]>,
    a_rr: Box<[f64]>,
    a_sr: Box<[f64]>,
    a_tr: Box<[f64]>,
    a_ur: [f64; 16],
    a_vr: Box<[f64]>,
    a_wr: Box<[f64]>,
    a_xr: [f64; 99],
    a_yr: Box<[f64]>,
    a_zl: Box<[f64]>,
    a_zr: Box<[f64]>,
    a_vlfl: Box<[f64]>,
    a_vlfr: Box<[f64]>,
    feedback_al: f64,
    feedback_bl: f64,
    feedback_cl: f64,
    feedback_dl: f64,
    feedback_el: f64,
    feedback_er: f64,
    feedback_jr: f64,
    feedback_or: f64,
    feedback_tr: f64,
    feedback_yr: f64,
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
    count_ql: i32,
    count_rl: i32,
    count_sl: i32,
    count_tl: i32,
    count_ul: i32,
    count_vl: i32,
    count_wl: i32,
    count_xl: i32,
    count_yl: i32,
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
    count_qr: i32,
    count_rr: i32,
    count_sr: i32,
    count_tr: i32,
    count_ur: i32,
    count_vr: i32,
    count_wr: i32,
    count_xr: i32,
    count_yr: i32,
    count_z: i32,
    count_vlf: i32,
    cycle: i32,
    pear_a: [f64; 40],
    pear_b: [f64; 40],
    pear_c: [f64; 40],
    pear_d: [f64; 40],
    pear_e: [f64; 40],
    pear_f: [f64; 40],
    vibrato_l: f64,
    vibrato_r: f64,
    vib_al: f64,
    vib_ar: f64,
    vib_bl: f64,
    vib_br: f64,
    sub_al: f64,
    sub_ar: f64,
    sub_bl: f64,
    sub_br: f64,
    sub_cl: f64,
    sub_cr: f64,
    sb_al: f64,
    sb_ar: f64,
    sb_bl: f64,
    sb_br: f64,
    sb_cl: f64,
    sb_cr: f64,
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
            gain_out_l: 0.0,
            gain_out_r: 1.0,
            e_al: [0.0; 83],
            e_bl: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_bl), 0.0, 765),
            e_cl: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_cl), 0.0, 987),
            e_dl: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_dl), 0.0, 533),
            e_el: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_el), 0.0, 450),
            e_fl: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_fl), 0.0, 1133),
            e_gl: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_gl), 0.0, 135),
            e_hl: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_hl), 0.0, 713),
            e_il: [0.0; 27],
            e_jl: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_jl), 0.0, 2149),
            e_kl: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_kl), 0.0, 359),
            e_ll: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_ll), 0.0, 1174),
            e_ml: [0.0; 16],
            e_nl: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_nl), 0.0, 2787),
            e_ol: [0.0; 63],
            e_pl: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_pl), 0.0, 1520),
            e_ar: [0.0; 83],
            e_br: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_br), 0.0, 765),
            e_cr: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_cr), 0.0, 987),
            e_dr: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_dr), 0.0, 533),
            e_er: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_er), 0.0, 450),
            e_fr: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_fr), 0.0, 1133),
            e_gr: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_gr), 0.0, 135),
            e_hr: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_hr), 0.0, 713),
            e_ir: [0.0; 27],
            e_jr: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_jr), 0.0, 2149),
            e_kr: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_kr), 0.0, 359),
            e_lr: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_lr), 0.0, 1174),
            e_mr: [0.0; 16],
            e_nr: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_nr), 0.0, 2787),
            e_or: [0.0; 63],
            e_pr: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_pr), 0.0, 1520),
            short_al: 1,
            short_bl: 1,
            short_cl: 1,
            short_dl: 1,
            short_el: 1,
            short_fl: 1,
            short_gl: 1,
            short_hl: 1,
            short_il: 1,
            short_jl: 1,
            short_kl: 1,
            short_ll: 1,
            short_ml: 1,
            short_nl: 1,
            short_ol: 1,
            short_pl: 1,
            short_ar: 1,
            short_br: 1,
            short_cr: 1,
            short_dr: 1,
            short_er: 1,
            short_fr: 1,
            short_gr: 1,
            short_hr: 1,
            short_ir: 1,
            short_jr: 1,
            short_kr: 1,
            short_lr: 1,
            short_mr: 1,
            short_nr: 1,
            short_or: 1,
            short_pr: 1,
            a_al: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_al), 0.0, 876),
            a_bl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_bl), 0.0, 1042),
            a_cl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_cl), 0.0, 1210),
            a_dl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_dl), 0.0, 302),
            a_el: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_el), 0.0, 472),
            a_fl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_fl), 0.0, 889),
            a_gl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_gl), 0.0, 178),
            a_hl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_hl), 0.0, 1461),
            a_il: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_il), 0.0, 804),
            a_jl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_jl), 0.0, 366),
            a_kl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_kl), 0.0, 1437),
            a_ll: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ll), 0.0, 343),
            a_ml: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ml), 0.0, 191),
            a_nl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_nl), 0.0, 1413),
            a_ol: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ol), 0.0, 1019),
            a_pl: [0.0; 28],
            a_ql: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ql), 0.0, 812),
            a_rl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_rl), 0.0, 506),
            a_sl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_sl), 0.0, 1473),
            a_tl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_tl), 0.0, 1107),
            a_ul: [0.0; 16],
            a_vl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_vl), 0.0, 1124),
            a_wl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_wl), 0.0, 1320),
            a_xl: [0.0; 99],
            a_yl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_yl), 0.0, 1275),
            a_ar: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ar), 0.0, 876),
            a_br: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_br), 0.0, 1042),
            a_cr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_cr), 0.0, 1210),
            a_dr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_dr), 0.0, 302),
            a_er: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_er), 0.0, 472),
            a_fr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_fr), 0.0, 889),
            a_gr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_gr), 0.0, 178),
            a_hr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_hr), 0.0, 1461),
            a_ir: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ir), 0.0, 804),
            a_jr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_jr), 0.0, 366),
            a_kr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_kr), 0.0, 1437),
            a_lr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_lr), 0.0, 343),
            a_mr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_mr), 0.0, 191),
            a_nr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_nr), 0.0, 1413),
            a_or: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_or), 0.0, 1019),
            a_pr: [0.0; 28],
            a_qr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_qr), 0.0, 812),
            a_rr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_rr), 0.0, 506),
            a_sr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_sr), 0.0, 1473),
            a_tr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_tr), 0.0, 1107),
            a_ur: [0.0; 16],
            a_vr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_vr), 0.0, 1124),
            a_wr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_wr), 0.0, 1320),
            a_xr: [0.0; 99],
            a_yr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_yr), 0.0, 1275),
            a_zl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_zl), 0.0, 1019),
            a_zr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_zr), 0.0, 1019),
            a_vlfl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_vlfl), 0.0, 11005),
            a_vlfr: crate::buffer(old.map(|s| &mut s.a_vlfr), 0.0, 11005),
            feedback_al: 0.0,
            feedback_bl: 0.0,
            feedback_cl: 0.0,
            feedback_dl: 0.0,
            feedback_el: 0.0,
            feedback_er: 0.0,
            feedback_jr: 0.0,
            feedback_or: 0.0,
            feedback_tr: 0.0,
            feedback_yr: 0.0,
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
            count_ql: 1,
            count_rl: 1,
            count_sl: 1,
            count_tl: 1,
            count_ul: 1,
            count_vl: 1,
            count_wl: 1,
            count_xl: 1,
            count_yl: 1,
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
            count_qr: 1,
            count_rr: 1,
            count_sr: 1,
            count_tr: 1,
            count_ur: 1,
            count_vr: 1,
            count_wr: 1,
            count_xr: 1,
            count_yr: 1,
            count_z: 1,
            count_vlf: 1,
            cycle: 0,
            pear_a: [0.0; 40],
            pear_b: [0.0; 40],
            pear_c: [0.0; 40],
            pear_d: [0.0; 40],
            pear_e: [0.0; 40],
            pear_f: [0.0; 40],
            vibrato_l: 0.0,
            vibrato_r: 0.7853981633974483,
            vib_al: 0.0,
            vib_ar: 0.0,
            vib_bl: 0.0,
            vib_br: 0.0,
            sub_al: 0.0,
            sub_ar: 0.0,
            sub_bl: 0.0,
            sub_br: 0.0,
            sub_cl: 0.0,
            sub_cr: 0.0,
            sb_al: 0.0,
            sb_ar: 0.0,
            sb_bl: 0.0,
            sb_br: 0.0,
            sb_cl: 0.0,
            sb_cr: 0.0,
            noise: crate::noise::Stereo::default(),
        };
        state.gain_out_l = state.gain_out_r;
        state.vib_br = 0.0;
        state.vib_bl = 0.0;
        state.vib_ar = 0.0;
        state.vib_al = state.vib_ar;
        state.vibrato_l = state.vib_al;
        state.sub_cr = 0.0;
        state.sub_cl = 0.0;
        state.sub_br = 0.0;
        state.sub_bl = state.sub_br;
        state.sub_ar = state.sub_bl;
        state.sub_al = state.sub_ar;
        state.sb_cr = 0.0;
        state.sb_cl = 0.0;
        state.sb_br = 0.0;
        state.sb_bl = state.sb_br;
        state.sb_ar = state.sb_bl;
        state.sb_al = state.sb_ar;
        state
    }
}

impl Kernel<1> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_wetness] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut cycle_end: i32 = f64::floor(overallscale) as i32;
        cycle_end = cycle_end.clamp(1, 4);
        if self.cycle > cycle_end - 1 {
            self.cycle = cycle_end - 1;
        }
        let adj_predelay: i32 = PREDELAY;
        let adj_sub_delay: i32 = VLFPREDELAY;
        let pear_stages: i32 = 5;
        let pear: f64 = 0.388;
        let pear_scaled: f64 = pear * 0.388 / f64::from(cycle_end);
        let mut wet = f64::from(control_wetness) * 2.0;
        let mut dry: f64 = 2.0 - wet;
        wet = wet.clamp(0.0, 1.0);
        dry = dry.clamp(0.0, 1.0);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut dry_sample_l: f64 = input_sample_l;
            let mut dry_sample_r: f64 = input_sample_r;
            self.cycle += 1;
            if self.cycle == cycle_end {
                self.a_zl[self.count_z as usize] = input_sample_l;
                self.a_zr[self.count_z as usize] = input_sample_r;
                self.count_z += 1;
                if self.count_z < 0 || self.count_z > adj_predelay {
                    self.count_z = 0;
                }
                input_sample_l = self.a_zl[(self.count_z
                    - (if self.count_z > adj_predelay {
                        adj_predelay + 1
                    } else {
                        0
                    })) as usize];
                input_sample_r = self.a_zr[(self.count_z
                    - (if self.count_z > adj_predelay {
                        adj_predelay + 1
                    } else {
                        0
                    })) as usize];
                let mut out_sample_l: f64 = input_sample_l * 0.00187;
                let mut out_sample_r: f64 = input_sample_r * 0.00187;
                let mut scale: f64 = 0.5 + f64::abs(out_sample_l * 0.5);
                out_sample_l = self.sub_al + f64::sin(self.sub_al - out_sample_l) * scale;
                self.sub_al = out_sample_l * scale;
                scale = 0.5 + f64::abs(out_sample_r * 0.5);
                out_sample_r = self.sub_ar + f64::sin(self.sub_ar - out_sample_r) * scale;
                self.sub_ar = out_sample_r * scale;
                scale = 0.5 + f64::abs(out_sample_l * 0.5);
                out_sample_l = self.sub_bl + f64::sin(self.sub_bl - out_sample_l) * scale;
                self.sub_bl = out_sample_l * scale;
                scale = 0.5 + f64::abs(out_sample_r * 0.5);
                out_sample_r = self.sub_br + f64::sin(self.sub_br - out_sample_r) * scale;
                self.sub_br = out_sample_r * scale;
                scale = 0.5 + f64::abs(out_sample_l * 0.5);
                out_sample_l = self.sub_cl + f64::sin(self.sub_cl - out_sample_l) * scale;
                self.sub_cl = out_sample_l * scale;
                scale = 0.5 + f64::abs(out_sample_r * 0.5);
                out_sample_r = self.sub_cr + f64::sin(self.sub_cr - out_sample_r) * scale;
                self.sub_cr = out_sample_r * scale;
                out_sample_l = -out_sample_l;
                out_sample_r = -out_sample_r;
                out_sample_l = out_sample_l.clamp(-0.25, 0.25);
                out_sample_r = out_sample_r.clamp(-0.25, 0.25);
                out_sample_l *= 16.0;
                out_sample_r *= 16.0;
                input_sample_l -= out_sample_l;
                input_sample_r -= out_sample_r;
                let mut early_al: f64 = input_sample_l
                    - self.e_al[(self.short_al + 1
                        - (if self.short_al + 1 > SHORT_A {
                            SHORT_A + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut early_bl: f64 = input_sample_l
                    - self.e_bl[(self.short_bl + 1
                        - (if self.short_bl + 1 > SHORT_B {
                            SHORT_B + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut early_cl: f64 = input_sample_l
                    - self.e_cl[(self.short_cl + 1
                        - (if self.short_cl + 1 > SHORT_C {
                            SHORT_C + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut early_dl: f64 = input_sample_l
                    - self.e_dl[(self.short_dl + 1
                        - (if self.short_dl + 1 > SHORT_D {
                            SHORT_D + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut early_dr: f64 = input_sample_r
                    - self.e_dr[(self.short_dr + 1
                        - (if self.short_dr + 1 > SHORT_D {
                            SHORT_D + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut early_hr: f64 = input_sample_r
                    - self.e_hr[(self.short_hr + 1
                        - (if self.short_hr + 1 > SHORT_H {
                            SHORT_H + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut early_lr: f64 = input_sample_r
                    - self.e_lr[(self.short_lr + 1
                        - (if self.short_lr + 1 > SHORT_L {
                            SHORT_L + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut early_pr: f64 = input_sample_r
                    - self.e_pr[(self.short_pr + 1
                        - (if self.short_pr + 1 > SHORT_P {
                            SHORT_P + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                self.e_al[self.short_al as usize] = early_al;
                early_al *= 0.6180339887498949;
                self.e_bl[self.short_bl as usize] = early_bl;
                early_bl *= 0.6180339887498949;
                self.e_cl[self.short_cl as usize] = early_cl;
                early_cl *= 0.6180339887498949;
                self.e_dl[self.short_dl as usize] = early_dl;
                early_dl *= 0.6180339887498949;
                self.e_dr[self.short_dr as usize] = early_dr;
                early_dr *= 0.6180339887498949;
                self.e_hr[self.short_hr as usize] = early_hr;
                early_hr *= 0.6180339887498949;
                self.e_lr[self.short_lr as usize] = early_lr;
                early_lr *= 0.6180339887498949;
                self.e_pr[self.short_pr as usize] = early_pr;
                early_pr *= 0.6180339887498949;
                self.short_al += 1;
                if self.short_al < 0 || self.short_al > SHORT_A {
                    self.short_al = 0;
                }
                self.short_bl += 1;
                if self.short_bl < 0 || self.short_bl > SHORT_B {
                    self.short_bl = 0;
                }
                self.short_cl += 1;
                if self.short_cl < 0 || self.short_cl > SHORT_C {
                    self.short_cl = 0;
                }
                self.short_dl += 1;
                if self.short_dl < 0 || self.short_dl > SHORT_D {
                    self.short_dl = 0;
                }
                self.short_dr += 1;
                if self.short_dr < 0 || self.short_dr > SHORT_D {
                    self.short_dr = 0;
                }
                self.short_hr += 1;
                if self.short_hr < 0 || self.short_hr > SHORT_H {
                    self.short_hr = 0;
                }
                self.short_lr += 1;
                if self.short_lr < 0 || self.short_lr > SHORT_L {
                    self.short_lr = 0;
                }
                self.short_pr += 1;
                if self.short_pr < 0 || self.short_pr > SHORT_P {
                    self.short_pr = 0;
                }
                early_al += self.e_al[(self.short_al
                    - (if self.short_al > SHORT_A {
                        SHORT_A + 1
                    } else {
                        0
                    })) as usize];
                early_bl += self.e_bl[(self.short_bl
                    - (if self.short_bl > SHORT_B {
                        SHORT_B + 1
                    } else {
                        0
                    })) as usize];
                early_cl += self.e_cl[(self.short_cl
                    - (if self.short_cl > SHORT_C {
                        SHORT_C + 1
                    } else {
                        0
                    })) as usize];
                early_dl += self.e_dl[(self.short_dl
                    - (if self.short_dl > SHORT_D {
                        SHORT_D + 1
                    } else {
                        0
                    })) as usize];
                early_dr += self.e_dr[(self.short_dr
                    - (if self.short_dr > SHORT_D {
                        SHORT_D + 1
                    } else {
                        0
                    })) as usize];
                early_hr += self.e_hr[(self.short_hr
                    - (if self.short_hr > SHORT_H {
                        SHORT_H + 1
                    } else {
                        0
                    })) as usize];
                early_lr += self.e_lr[(self.short_lr
                    - (if self.short_lr > SHORT_L {
                        SHORT_L + 1
                    } else {
                        0
                    })) as usize];
                early_pr += self.e_pr[(self.short_pr
                    - (if self.short_pr > SHORT_P {
                        SHORT_P + 1
                    } else {
                        0
                    })) as usize];
                let mut early_el: f64 = early_al
                    - (early_bl + early_cl + early_dl)
                    - self.e_el[(self.short_el + 1
                        - (if self.short_el + 1 > SHORT_E {
                            SHORT_E + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut early_fl: f64 = early_bl
                    - (early_al + early_cl + early_dl)
                    - self.e_fl[(self.short_fl + 1
                        - (if self.short_fl + 1 > SHORT_F {
                            SHORT_F + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut early_gl: f64 = early_cl
                    - (early_al + early_bl + early_dl)
                    - self.e_gl[(self.short_gl + 1
                        - (if self.short_gl + 1 > SHORT_G {
                            SHORT_G + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut early_hl: f64 = early_dl
                    - (early_al + early_bl + early_cl)
                    - self.e_hl[(self.short_hl + 1
                        - (if self.short_hl + 1 > SHORT_H {
                            SHORT_H + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut early_cr: f64 = early_dr
                    - (early_hr + early_lr + early_pr)
                    - self.e_cr[(self.short_cr + 1
                        - (if self.short_cr + 1 > SHORT_C {
                            SHORT_C + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut early_gr: f64 = early_hr
                    - (early_dr + early_lr + early_pr)
                    - self.e_gr[(self.short_gr + 1
                        - (if self.short_gr + 1 > SHORT_G {
                            SHORT_G + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut early_kr: f64 = early_lr
                    - (early_dr + early_hr + early_pr)
                    - self.e_kr[(self.short_kr + 1
                        - (if self.short_kr + 1 > SHORT_K {
                            SHORT_K + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut early_or: f64 = early_pr
                    - (early_dr + early_hr + early_lr)
                    - self.e_or[(self.short_or + 1
                        - (if self.short_or + 1 > SHORT_O {
                            SHORT_O + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                self.e_el[self.short_el as usize] = early_el;
                early_el *= 0.6180339887498949;
                self.e_fl[self.short_fl as usize] = early_fl;
                early_fl *= 0.6180339887498949;
                self.e_gl[self.short_gl as usize] = early_gl;
                early_gl *= 0.6180339887498949;
                self.e_hl[self.short_hl as usize] = early_hl;
                early_hl *= 0.6180339887498949;
                self.e_cr[self.short_cr as usize] = early_cr;
                early_cr *= 0.6180339887498949;
                self.e_gr[self.short_gr as usize] = early_gr;
                early_gr *= 0.6180339887498949;
                self.e_kr[self.short_kr as usize] = early_kr;
                early_kr *= 0.6180339887498949;
                self.e_or[self.short_or as usize] = early_or;
                early_or *= 0.6180339887498949;
                self.short_el += 1;
                if self.short_el < 0 || self.short_el > SHORT_E {
                    self.short_el = 0;
                }
                self.short_fl += 1;
                if self.short_fl < 0 || self.short_fl > SHORT_F {
                    self.short_fl = 0;
                }
                self.short_gl += 1;
                if self.short_gl < 0 || self.short_gl > SHORT_G {
                    self.short_gl = 0;
                }
                self.short_hl += 1;
                if self.short_hl < 0 || self.short_hl > SHORT_H {
                    self.short_hl = 0;
                }
                self.short_cr += 1;
                if self.short_cr < 0 || self.short_cr > SHORT_C {
                    self.short_cr = 0;
                }
                self.short_gr += 1;
                if self.short_gr < 0 || self.short_gr > SHORT_G {
                    self.short_gr = 0;
                }
                self.short_kr += 1;
                if self.short_kr < 0 || self.short_kr > SHORT_K {
                    self.short_kr = 0;
                }
                self.short_or += 1;
                if self.short_or < 0 || self.short_or > SHORT_O {
                    self.short_or = 0;
                }
                early_el += self.e_el[(self.short_el
                    - (if self.short_el > SHORT_E {
                        SHORT_E + 1
                    } else {
                        0
                    })) as usize];
                early_fl += self.e_fl[(self.short_fl
                    - (if self.short_fl > SHORT_F {
                        SHORT_F + 1
                    } else {
                        0
                    })) as usize];
                early_gl += self.e_gl[(self.short_gl
                    - (if self.short_gl > SHORT_G {
                        SHORT_G + 1
                    } else {
                        0
                    })) as usize];
                early_hl += self.e_hl[(self.short_hl
                    - (if self.short_hl > SHORT_H {
                        SHORT_H + 1
                    } else {
                        0
                    })) as usize];
                early_cr += self.e_cr[(self.short_cr
                    - (if self.short_cr > SHORT_C {
                        SHORT_C + 1
                    } else {
                        0
                    })) as usize];
                early_gr += self.e_gr[(self.short_gr
                    - (if self.short_gr > SHORT_G {
                        SHORT_G + 1
                    } else {
                        0
                    })) as usize];
                early_kr += self.e_kr[(self.short_kr
                    - (if self.short_kr > SHORT_K {
                        SHORT_K + 1
                    } else {
                        0
                    })) as usize];
                early_or += self.e_or[(self.short_or
                    - (if self.short_or > SHORT_O {
                        SHORT_O + 1
                    } else {
                        0
                    })) as usize];
                let mut early_il: f64 = early_el
                    - (early_fl + early_gl + early_hl)
                    - self.e_il[(self.short_il + 1
                        - (if self.short_il + 1 > SHORT_I {
                            SHORT_I + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut early_jl: f64 = early_fl
                    - (early_el + early_gl + early_hl)
                    - self.e_jl[(self.short_jl + 1
                        - (if self.short_jl + 1 > SHORT_J {
                            SHORT_J + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut early_kl: f64 = early_gl
                    - (early_el + early_fl + early_hl)
                    - self.e_kl[(self.short_kl + 1
                        - (if self.short_kl + 1 > SHORT_K {
                            SHORT_K + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut early_ll: f64 = early_hl
                    - (early_el + early_fl + early_gl)
                    - self.e_ll[(self.short_ll + 1
                        - (if self.short_ll + 1 > SHORT_L {
                            SHORT_L + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut early_br: f64 = early_cr
                    - (early_gr + early_kr + early_or)
                    - self.e_br[(self.short_br + 1
                        - (if self.short_br + 1 > SHORT_B {
                            SHORT_B + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut early_fr: f64 = early_gr
                    - (early_cr + early_kr + early_or)
                    - self.e_fr[(self.short_fr + 1
                        - (if self.short_fr + 1 > SHORT_F {
                            SHORT_F + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut early_jr: f64 = early_kr
                    - (early_cr + early_gr + early_or)
                    - self.e_jr[(self.short_jr + 1
                        - (if self.short_jr + 1 > SHORT_J {
                            SHORT_J + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut early_nr: f64 = early_or
                    - (early_cr + early_gr + early_kr)
                    - self.e_nr[(self.short_nr + 1
                        - (if self.short_nr + 1 > SHORT_N {
                            SHORT_N + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                self.e_il[self.short_il as usize] = early_il;
                early_il *= 0.6180339887498949;
                self.e_jl[self.short_jl as usize] = early_jl;
                early_jl *= 0.6180339887498949;
                self.e_kl[self.short_kl as usize] = early_kl;
                early_kl *= 0.6180339887498949;
                self.e_ll[self.short_ll as usize] = early_ll;
                early_ll *= 0.6180339887498949;
                self.e_br[self.short_br as usize] = early_br;
                early_br *= 0.6180339887498949;
                self.e_fr[self.short_fr as usize] = early_fr;
                early_fr *= 0.6180339887498949;
                self.e_jr[self.short_jr as usize] = early_jr;
                early_jr *= 0.6180339887498949;
                self.e_nr[self.short_nr as usize] = early_nr;
                early_nr *= 0.6180339887498949;
                self.short_il += 1;
                if self.short_il < 0 || self.short_il > SHORT_I {
                    self.short_il = 0;
                }
                self.short_jl += 1;
                if self.short_jl < 0 || self.short_jl > SHORT_J {
                    self.short_jl = 0;
                }
                self.short_kl += 1;
                if self.short_kl < 0 || self.short_kl > SHORT_K {
                    self.short_kl = 0;
                }
                self.short_ll += 1;
                if self.short_ll < 0 || self.short_ll > SHORT_L {
                    self.short_ll = 0;
                }
                self.short_br += 1;
                if self.short_br < 0 || self.short_br > SHORT_B {
                    self.short_br = 0;
                }
                self.short_fr += 1;
                if self.short_fr < 0 || self.short_fr > SHORT_F {
                    self.short_fr = 0;
                }
                self.short_jr += 1;
                if self.short_jr < 0 || self.short_jr > SHORT_J {
                    self.short_jr = 0;
                }
                self.short_nr += 1;
                if self.short_nr < 0 || self.short_nr > SHORT_N {
                    self.short_nr = 0;
                }
                early_il += self.e_il[(self.short_il
                    - (if self.short_il > SHORT_I {
                        SHORT_I + 1
                    } else {
                        0
                    })) as usize];
                early_jl += self.e_jl[(self.short_jl
                    - (if self.short_jl > SHORT_J {
                        SHORT_J + 1
                    } else {
                        0
                    })) as usize];
                early_kl += self.e_kl[(self.short_kl
                    - (if self.short_kl > SHORT_K {
                        SHORT_K + 1
                    } else {
                        0
                    })) as usize];
                early_ll += self.e_ll[(self.short_ll
                    - (if self.short_ll > SHORT_L {
                        SHORT_L + 1
                    } else {
                        0
                    })) as usize];
                early_br += self.e_br[(self.short_br
                    - (if self.short_br > SHORT_B {
                        SHORT_B + 1
                    } else {
                        0
                    })) as usize];
                early_fr += self.e_fr[(self.short_fr
                    - (if self.short_fr > SHORT_F {
                        SHORT_F + 1
                    } else {
                        0
                    })) as usize];
                early_jr += self.e_jr[(self.short_jr
                    - (if self.short_jr > SHORT_J {
                        SHORT_J + 1
                    } else {
                        0
                    })) as usize];
                early_nr += self.e_nr[(self.short_nr
                    - (if self.short_nr > SHORT_N {
                        SHORT_N + 1
                    } else {
                        0
                    })) as usize];
                let mut early_ml: f64 = early_il
                    - (early_jl + early_kl + early_ll)
                    - self.e_ml[(self.short_ml + 1
                        - (if self.short_ml + 1 > SHORT_M {
                            SHORT_M + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut early_nl: f64 = early_jl
                    - (early_il + early_kl + early_ll)
                    - self.e_nl[(self.short_nl + 1
                        - (if self.short_nl + 1 > SHORT_N {
                            SHORT_N + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut early_ol: f64 = early_kl
                    - (early_il + early_jl + early_ll)
                    - self.e_ol[(self.short_ol + 1
                        - (if self.short_ol + 1 > SHORT_O {
                            SHORT_O + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut early_pl: f64 = early_ll
                    - (early_il + early_jl + early_kl)
                    - self.e_pl[(self.short_pl + 1
                        - (if self.short_pl + 1 > SHORT_P {
                            SHORT_P + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut early_ar: f64 = early_br
                    - (early_fr + early_jr + early_nr)
                    - self.e_ar[(self.short_ar + 1
                        - (if self.short_ar + 1 > SHORT_A {
                            SHORT_A + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut early_er: f64 = early_fr
                    - (early_br + early_jr + early_nr)
                    - self.e_er[(self.short_er + 1
                        - (if self.short_er + 1 > SHORT_E {
                            SHORT_E + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut early_ir: f64 = early_jr
                    - (early_br + early_fr + early_nr)
                    - self.e_ir[(self.short_ir + 1
                        - (if self.short_ir + 1 > SHORT_I {
                            SHORT_I + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut early_mr: f64 = early_nr
                    - (early_br + early_fr + early_jr)
                    - self.e_mr[(self.short_mr + 1
                        - (if self.short_mr + 1 > SHORT_M {
                            SHORT_M + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                self.e_ml[self.short_ml as usize] = early_ml;
                early_ml *= 0.6180339887498949;
                self.e_nl[self.short_nl as usize] = early_nl;
                early_nl *= 0.6180339887498949;
                self.e_ol[self.short_ol as usize] = early_ol;
                early_ol *= 0.6180339887498949;
                self.e_pl[self.short_pl as usize] = early_pl;
                early_pl *= 0.6180339887498949;
                self.e_ar[self.short_ar as usize] = early_ar;
                early_ar *= 0.6180339887498949;
                self.e_er[self.short_er as usize] = early_er;
                early_er *= 0.6180339887498949;
                self.e_ir[self.short_ir as usize] = early_ir;
                early_ir *= 0.6180339887498949;
                self.e_mr[self.short_mr as usize] = early_mr;
                early_mr *= 0.6180339887498949;
                self.short_ml += 1;
                if self.short_ml < 0 || self.short_ml > SHORT_M {
                    self.short_ml = 0;
                }
                self.short_nl += 1;
                if self.short_nl < 0 || self.short_nl > SHORT_N {
                    self.short_nl = 0;
                }
                self.short_ol += 1;
                if self.short_ol < 0 || self.short_ol > SHORT_O {
                    self.short_ol = 0;
                }
                self.short_pl += 1;
                if self.short_pl < 0 || self.short_pl > SHORT_P {
                    self.short_pl = 0;
                }
                self.short_ar += 1;
                if self.short_ar < 0 || self.short_ar > SHORT_A {
                    self.short_ar = 0;
                }
                self.short_er += 1;
                if self.short_er < 0 || self.short_er > SHORT_E {
                    self.short_er = 0;
                }
                self.short_ir += 1;
                if self.short_ir < 0 || self.short_ir > SHORT_I {
                    self.short_ir = 0;
                }
                self.short_mr += 1;
                if self.short_mr < 0 || self.short_mr > SHORT_M {
                    self.short_mr = 0;
                }
                early_ml += self.e_ml[(self.short_ml
                    - (if self.short_ml > SHORT_M {
                        SHORT_M + 1
                    } else {
                        0
                    })) as usize];
                early_nl += self.e_nl[(self.short_nl
                    - (if self.short_nl > SHORT_N {
                        SHORT_N + 1
                    } else {
                        0
                    })) as usize];
                early_ol += self.e_ol[(self.short_ol
                    - (if self.short_ol > SHORT_O {
                        SHORT_O + 1
                    } else {
                        0
                    })) as usize];
                early_pl += self.e_pl[(self.short_pl
                    - (if self.short_pl > SHORT_P {
                        SHORT_P + 1
                    } else {
                        0
                    })) as usize];
                early_ar += self.e_ar[(self.short_ar
                    - (if self.short_ar > SHORT_A {
                        SHORT_A + 1
                    } else {
                        0
                    })) as usize];
                early_er += self.e_er[(self.short_er
                    - (if self.short_er > SHORT_E {
                        SHORT_E + 1
                    } else {
                        0
                    })) as usize];
                early_ir += self.e_ir[(self.short_ir
                    - (if self.short_ir > SHORT_I {
                        SHORT_I + 1
                    } else {
                        0
                    })) as usize];
                early_mr += self.e_mr[(self.short_mr
                    - (if self.short_mr > SHORT_M {
                        SHORT_M + 1
                    } else {
                        0
                    })) as usize];
                let early_reflections_l: f64 = -(early_ml + early_nl + early_ol + early_pl) / 8.0;
                let early_reflections_r: f64 = -(early_ar + early_er + early_ir + early_mr) / 8.0;
                self.a_vlfl[self.count_vlf as usize] = out_sample_l;
                self.a_vlfr[self.count_vlf as usize] = out_sample_r;
                self.count_vlf += 1;
                if self.count_vlf < 0 || self.count_vlf > adj_sub_delay {
                    self.count_vlf = 0;
                }
                out_sample_l = self.a_vlfl[(self.count_vlf
                    - (if self.count_vlf > adj_sub_delay {
                        adj_sub_delay + 1
                    } else {
                        0
                    })) as usize]
                    * 2.0;
                out_sample_r = self.a_vlfr[(self.count_vlf
                    - (if self.count_vlf > adj_sub_delay {
                        adj_sub_delay + 1
                    } else {
                        0
                    })) as usize]
                    * 2.0;
                input_sample_l += out_sample_l;
                input_sample_r += out_sample_r;
                self.a_al[self.count_al as usize] = input_sample_l + self.feedback_al * 0.000285;
                self.a_bl[self.count_bl as usize] = input_sample_l + self.feedback_bl * 0.000285;
                self.a_cl[self.count_cl as usize] = input_sample_l + self.feedback_cl * 0.000285;
                self.a_dl[self.count_dl as usize] = input_sample_l + self.feedback_dl * 0.000285;
                self.a_el[self.count_el as usize] = input_sample_l + self.feedback_el * 0.000285;
                self.a_er[self.count_er as usize] = input_sample_r + self.feedback_er * 0.000285;
                self.a_jr[self.count_jr as usize] = input_sample_r + self.feedback_jr * 0.000285;
                self.a_or[self.count_or as usize] = input_sample_r + self.feedback_or * 0.000285;
                self.a_tr[self.count_tr as usize] = input_sample_r + self.feedback_tr * 0.000285;
                self.a_yr[self.count_yr as usize] = input_sample_r + self.feedback_yr * 0.000285;
                self.count_al += 1;
                if self.count_al < 0 || self.count_al > DELAY_A {
                    self.count_al = 0;
                }
                self.count_bl += 1;
                if self.count_bl < 0 || self.count_bl > DELAY_B {
                    self.count_bl = 0;
                }
                self.count_cl += 1;
                if self.count_cl < 0 || self.count_cl > DELAY_C {
                    self.count_cl = 0;
                }
                self.count_dl += 1;
                if self.count_dl < 0 || self.count_dl > DELAY_D {
                    self.count_dl = 0;
                }
                self.count_el += 1;
                if self.count_el < 0 || self.count_el > DELAY_E {
                    self.count_el = 0;
                }
                self.count_er += 1;
                if self.count_er < 0 || self.count_er > DELAY_E {
                    self.count_er = 0;
                }
                self.count_jr += 1;
                if self.count_jr < 0 || self.count_jr > DELAY_J {
                    self.count_jr = 0;
                }
                self.count_or += 1;
                if self.count_or < 0 || self.count_or > DELAY_O {
                    self.count_or = 0;
                }
                self.count_tr += 1;
                if self.count_tr < 0 || self.count_tr > DELAY_T {
                    self.count_tr = 0;
                }
                self.count_yr += 1;
                if self.count_yr < 0 || self.count_yr > DELAY_Y {
                    self.count_yr = 0;
                }
                let out_al: f64 = self.a_al[(self.count_al
                    - (if self.count_al > DELAY_A {
                        DELAY_A + 1
                    } else {
                        0
                    })) as usize];
                let out_bl: f64 = self.a_bl[(self.count_bl
                    - (if self.count_bl > DELAY_B {
                        DELAY_B + 1
                    } else {
                        0
                    })) as usize];
                let out_cl: f64 = self.a_cl[(self.count_cl
                    - (if self.count_cl > DELAY_C {
                        DELAY_C + 1
                    } else {
                        0
                    })) as usize];
                let out_dl: f64 = self.a_dl[(self.count_dl
                    - (if self.count_dl > DELAY_D {
                        DELAY_D + 1
                    } else {
                        0
                    })) as usize];
                let out_el: f64 = self.a_el[(self.count_el
                    - (if self.count_el > DELAY_E {
                        DELAY_E + 1
                    } else {
                        0
                    })) as usize];
                let out_er: f64 = self.a_er[(self.count_er
                    - (if self.count_er > DELAY_E {
                        DELAY_E + 1
                    } else {
                        0
                    })) as usize];
                let out_jr: f64 = self.a_jr[(self.count_jr
                    - (if self.count_jr > DELAY_J {
                        DELAY_J + 1
                    } else {
                        0
                    })) as usize];
                let out_or: f64 = self.a_or[(self.count_or
                    - (if self.count_or > DELAY_O {
                        DELAY_O + 1
                    } else {
                        0
                    })) as usize];
                let out_tr: f64 = self.a_tr[(self.count_tr
                    - (if self.count_tr > DELAY_T {
                        DELAY_T + 1
                    } else {
                        0
                    })) as usize];
                let out_yr: f64 = self.a_yr[(self.count_yr
                    - (if self.count_yr > DELAY_Y {
                        DELAY_Y + 1
                    } else {
                        0
                    })) as usize];
                self.a_fl[self.count_fl as usize] =
                    out_al * 3.0 - (out_bl + out_cl + out_dl + out_el) * 2.0;
                self.a_gl[self.count_gl as usize] =
                    out_bl * 3.0 - (out_al + out_cl + out_dl + out_el) * 2.0;
                self.a_hl[self.count_hl as usize] =
                    out_cl * 3.0 - (out_al + out_bl + out_dl + out_el) * 2.0;
                self.a_il[self.count_il as usize] =
                    out_dl * 3.0 - (out_al + out_bl + out_cl + out_el) * 2.0;
                self.a_jl[self.count_jl as usize] =
                    out_el * 3.0 - (out_al + out_bl + out_cl + out_dl) * 2.0;
                self.a_dr[self.count_dr as usize] =
                    out_er * 3.0 - (out_jr + out_or + out_tr + out_yr) * 2.0;
                self.a_ir[self.count_ir as usize] =
                    out_jr * 3.0 - (out_er + out_or + out_tr + out_yr) * 2.0;
                self.a_nr[self.count_nr as usize] =
                    out_or * 3.0 - (out_er + out_jr + out_tr + out_yr) * 2.0;
                self.a_sr[self.count_sr as usize] =
                    out_tr * 3.0 - (out_er + out_jr + out_or + out_yr) * 2.0;
                self.a_xr[self.count_xr as usize] =
                    out_yr * 3.0 - (out_er + out_jr + out_or + out_tr) * 2.0;
                self.count_fl += 1;
                if self.count_fl < 0 || self.count_fl > DELAY_F {
                    self.count_fl = 0;
                }
                self.count_gl += 1;
                if self.count_gl < 0 || self.count_gl > DELAY_G {
                    self.count_gl = 0;
                }
                self.count_hl += 1;
                if self.count_hl < 0 || self.count_hl > DELAY_H {
                    self.count_hl = 0;
                }
                self.count_il += 1;
                if self.count_il < 0 || self.count_il > DELAY_I {
                    self.count_il = 0;
                }
                self.count_jl += 1;
                if self.count_jl < 0 || self.count_jl > DELAY_J {
                    self.count_jl = 0;
                }
                self.count_dr += 1;
                if self.count_dr < 0 || self.count_dr > DELAY_D {
                    self.count_dr = 0;
                }
                self.count_ir += 1;
                if self.count_ir < 0 || self.count_ir > DELAY_I {
                    self.count_ir = 0;
                }
                self.count_nr += 1;
                if self.count_nr < 0 || self.count_nr > DELAY_N {
                    self.count_nr = 0;
                }
                self.count_sr += 1;
                if self.count_sr < 0 || self.count_sr > DELAY_S {
                    self.count_sr = 0;
                }
                self.count_xr += 1;
                if self.count_xr < 0 || self.count_xr > DELAY_X {
                    self.count_xr = 0;
                }
                let out_fl: f64 = self.a_fl[(self.count_fl
                    - (if self.count_fl > DELAY_F {
                        DELAY_F + 1
                    } else {
                        0
                    })) as usize];
                let out_gl: f64 = self.a_gl[(self.count_gl
                    - (if self.count_gl > DELAY_G {
                        DELAY_G + 1
                    } else {
                        0
                    })) as usize];
                let out_hl: f64 = self.a_hl[(self.count_hl
                    - (if self.count_hl > DELAY_H {
                        DELAY_H + 1
                    } else {
                        0
                    })) as usize];
                let out_il: f64 = self.a_il[(self.count_il
                    - (if self.count_il > DELAY_I {
                        DELAY_I + 1
                    } else {
                        0
                    })) as usize];
                let out_jl: f64 = self.a_jl[(self.count_jl
                    - (if self.count_jl > DELAY_J {
                        DELAY_J + 1
                    } else {
                        0
                    })) as usize];
                let out_dr: f64 = self.a_dr[(self.count_dr
                    - (if self.count_dr > DELAY_D {
                        DELAY_D + 1
                    } else {
                        0
                    })) as usize];
                let out_ir: f64 = self.a_ir[(self.count_ir
                    - (if self.count_ir > DELAY_I {
                        DELAY_I + 1
                    } else {
                        0
                    })) as usize];
                let out_nr: f64 = self.a_nr[(self.count_nr
                    - (if self.count_nr > DELAY_N {
                        DELAY_N + 1
                    } else {
                        0
                    })) as usize];
                let out_sr: f64 = self.a_sr[(self.count_sr
                    - (if self.count_sr > DELAY_S {
                        DELAY_S + 1
                    } else {
                        0
                    })) as usize];
                let out_xr: f64 = self.a_xr[(self.count_xr
                    - (if self.count_xr > DELAY_X {
                        DELAY_X + 1
                    } else {
                        0
                    })) as usize];
                self.a_kl[self.count_kl as usize] =
                    out_fl * 3.0 - (out_gl + out_hl + out_il + out_jl) * 2.0;
                self.a_ll[self.count_ll as usize] =
                    out_gl * 3.0 - (out_fl + out_hl + out_il + out_jl) * 2.0;
                self.a_ml[self.count_ml as usize] =
                    out_hl * 3.0 - (out_fl + out_gl + out_il + out_jl) * 2.0;
                self.a_nl[self.count_nl as usize] =
                    out_il * 3.0 - (out_fl + out_gl + out_hl + out_jl) * 2.0;
                self.a_ol[self.count_ol as usize] =
                    out_jl * 3.0 - (out_fl + out_gl + out_hl + out_il) * 2.0;
                self.a_cr[self.count_cr as usize] =
                    out_dr * 3.0 - (out_ir + out_nr + out_sr + out_xr) * 2.0;
                self.a_hr[self.count_hr as usize] =
                    out_ir * 3.0 - (out_dr + out_nr + out_sr + out_xr) * 2.0;
                self.a_mr[self.count_mr as usize] =
                    out_nr * 3.0 - (out_dr + out_ir + out_sr + out_xr) * 2.0;
                self.a_rr[self.count_rr as usize] =
                    out_sr * 3.0 - (out_dr + out_ir + out_nr + out_xr) * 2.0;
                self.a_wr[self.count_wr as usize] =
                    out_xr * 3.0 - (out_dr + out_ir + out_nr + out_sr) * 2.0;
                self.count_kl += 1;
                if self.count_kl < 0 || self.count_kl > DELAY_K {
                    self.count_kl = 0;
                }
                self.count_ll += 1;
                if self.count_ll < 0 || self.count_ll > DELAY_L {
                    self.count_ll = 0;
                }
                self.count_ml += 1;
                if self.count_ml < 0 || self.count_ml > DELAY_M {
                    self.count_ml = 0;
                }
                self.count_nl += 1;
                if self.count_nl < 0 || self.count_nl > DELAY_N {
                    self.count_nl = 0;
                }
                self.count_ol += 1;
                if self.count_ol < 0 || self.count_ol > DELAY_O {
                    self.count_ol = 0;
                }
                self.count_cr += 1;
                if self.count_cr < 0 || self.count_cr > DELAY_C {
                    self.count_cr = 0;
                }
                self.count_hr += 1;
                if self.count_hr < 0 || self.count_hr > DELAY_H {
                    self.count_hr = 0;
                }
                self.count_mr += 1;
                if self.count_mr < 0 || self.count_mr > DELAY_M {
                    self.count_mr = 0;
                }
                self.count_rr += 1;
                if self.count_rr < 0 || self.count_rr > DELAY_R {
                    self.count_rr = 0;
                }
                self.count_wr += 1;
                if self.count_wr < 0 || self.count_wr > DELAY_W {
                    self.count_wr = 0;
                }
                let out_kl: f64 = self.a_kl[(self.count_kl
                    - (if self.count_kl > DELAY_K {
                        DELAY_K + 1
                    } else {
                        0
                    })) as usize];
                let out_ll: f64 = self.a_ll[(self.count_ll
                    - (if self.count_ll > DELAY_L {
                        DELAY_L + 1
                    } else {
                        0
                    })) as usize];
                let out_ml: f64 = self.a_ml[(self.count_ml
                    - (if self.count_ml > DELAY_M {
                        DELAY_M + 1
                    } else {
                        0
                    })) as usize];
                let out_nl: f64 = self.a_nl[(self.count_nl
                    - (if self.count_nl > DELAY_N {
                        DELAY_N + 1
                    } else {
                        0
                    })) as usize];
                let out_ol: f64 = self.a_ol[(self.count_ol
                    - (if self.count_ol > DELAY_O {
                        DELAY_O + 1
                    } else {
                        0
                    })) as usize];
                let out_cr: f64 = self.a_cr[(self.count_cr
                    - (if self.count_cr > DELAY_C {
                        DELAY_C + 1
                    } else {
                        0
                    })) as usize];
                let out_hr: f64 = self.a_hr[(self.count_hr
                    - (if self.count_hr > DELAY_H {
                        DELAY_H + 1
                    } else {
                        0
                    })) as usize];
                let out_mr: f64 = self.a_mr[(self.count_mr
                    - (if self.count_mr > DELAY_M {
                        DELAY_M + 1
                    } else {
                        0
                    })) as usize];
                let out_rr: f64 = self.a_rr[(self.count_rr
                    - (if self.count_rr > DELAY_R {
                        DELAY_R + 1
                    } else {
                        0
                    })) as usize];
                let out_wr: f64 = self.a_wr[(self.count_wr
                    - (if self.count_wr > DELAY_W {
                        DELAY_W + 1
                    } else {
                        0
                    })) as usize];
                self.a_pl[self.count_pl as usize] =
                    out_kl * 3.0 - (out_ll + out_ml + out_nl + out_ol) * 2.0;
                self.a_ql[self.count_ql as usize] =
                    out_ll * 3.0 - (out_kl + out_ml + out_nl + out_ol) * 2.0;
                self.a_rl[self.count_rl as usize] =
                    out_ml * 3.0 - (out_kl + out_ll + out_nl + out_ol) * 2.0;
                self.a_sl[self.count_sl as usize] =
                    out_nl * 3.0 - (out_kl + out_ll + out_ml + out_ol) * 2.0;
                self.a_tl[self.count_tl as usize] =
                    out_ol * 3.0 - (out_kl + out_ll + out_ml + out_nl) * 2.0;
                self.a_br[self.count_br as usize] =
                    out_cr * 3.0 - (out_hr + out_mr + out_rr + out_wr) * 2.0;
                self.a_gr[self.count_gr as usize] =
                    out_hr * 3.0 - (out_cr + out_mr + out_rr + out_wr) * 2.0;
                self.a_lr[self.count_lr as usize] =
                    out_mr * 3.0 - (out_cr + out_hr + out_rr + out_wr) * 2.0;
                self.a_qr[self.count_qr as usize] =
                    out_rr * 3.0 - (out_cr + out_hr + out_mr + out_wr) * 2.0;
                self.a_vr[self.count_vr as usize] =
                    out_wr * 3.0 - (out_cr + out_hr + out_mr + out_rr) * 2.0;
                self.count_pl += 1;
                if self.count_pl < 0 || self.count_pl > DELAY_P {
                    self.count_pl = 0;
                }
                self.count_ql += 1;
                if self.count_ql < 0 || self.count_ql > DELAY_Q {
                    self.count_ql = 0;
                }
                self.count_rl += 1;
                if self.count_rl < 0 || self.count_rl > DELAY_R {
                    self.count_rl = 0;
                }
                self.count_sl += 1;
                if self.count_sl < 0 || self.count_sl > DELAY_S {
                    self.count_sl = 0;
                }
                self.count_tl += 1;
                if self.count_tl < 0 || self.count_tl > DELAY_T {
                    self.count_tl = 0;
                }
                self.count_br += 1;
                if self.count_br < 0 || self.count_br > DELAY_B {
                    self.count_br = 0;
                }
                self.count_gr += 1;
                if self.count_gr < 0 || self.count_gr > DELAY_G {
                    self.count_gr = 0;
                }
                self.count_lr += 1;
                if self.count_lr < 0 || self.count_lr > DELAY_L {
                    self.count_lr = 0;
                }
                self.count_qr += 1;
                if self.count_qr < 0 || self.count_qr > DELAY_Q {
                    self.count_qr = 0;
                }
                self.count_vr += 1;
                if self.count_vr < 0 || self.count_vr > DELAY_V {
                    self.count_vr = 0;
                }
                let out_pl: f64 = self.a_pl[(self.count_pl
                    - (if self.count_pl > DELAY_P {
                        DELAY_P + 1
                    } else {
                        0
                    })) as usize];
                let out_ql: f64 = self.a_ql[(self.count_ql
                    - (if self.count_ql > DELAY_Q {
                        DELAY_Q + 1
                    } else {
                        0
                    })) as usize];
                let out_rl: f64 = self.a_rl[(self.count_rl
                    - (if self.count_rl > DELAY_R {
                        DELAY_R + 1
                    } else {
                        0
                    })) as usize];
                let out_sl: f64 = self.a_sl[(self.count_sl
                    - (if self.count_sl > DELAY_S {
                        DELAY_S + 1
                    } else {
                        0
                    })) as usize];
                let out_tl: f64 = self.a_tl[(self.count_tl
                    - (if self.count_tl > DELAY_T {
                        DELAY_T + 1
                    } else {
                        0
                    })) as usize];
                let out_br: f64 = self.a_br[(self.count_br
                    - (if self.count_br > DELAY_B {
                        DELAY_B + 1
                    } else {
                        0
                    })) as usize];
                let out_gr: f64 = self.a_gr[(self.count_gr
                    - (if self.count_gr > DELAY_G {
                        DELAY_G + 1
                    } else {
                        0
                    })) as usize];
                let out_lr: f64 = self.a_lr[(self.count_lr
                    - (if self.count_lr > DELAY_L {
                        DELAY_L + 1
                    } else {
                        0
                    })) as usize];
                let out_qr: f64 = self.a_qr[(self.count_qr
                    - (if self.count_qr > DELAY_Q {
                        DELAY_Q + 1
                    } else {
                        0
                    })) as usize];
                let out_vr: f64 = self.a_vr[(self.count_vr
                    - (if self.count_vr > DELAY_V {
                        DELAY_V + 1
                    } else {
                        0
                    })) as usize];
                self.a_vl[self.count_vl as usize] =
                    out_ql * 3.0 - (out_pl + out_rl + out_sl + out_tl) * 2.0;
                self.a_wl[self.count_wl as usize] =
                    out_rl * 3.0 - (out_pl + out_ql + out_sl + out_tl) * 2.0;
                self.a_xl[self.count_xl as usize] =
                    out_sl * 3.0 - (out_pl + out_ql + out_rl + out_tl) * 2.0;
                self.a_yl[self.count_yl as usize] =
                    out_tl * 3.0 - (out_pl + out_ql + out_rl + out_sl) * 2.0;
                self.a_ar[self.count_ar as usize] =
                    out_br * 3.0 - (out_gr + out_lr + out_qr + out_vr) * 2.0;
                self.a_fr[self.count_fr as usize] =
                    out_gr * 3.0 - (out_br + out_lr + out_qr + out_vr) * 2.0;
                self.a_kr[self.count_kr as usize] =
                    out_lr * 3.0 - (out_br + out_gr + out_qr + out_vr) * 2.0;
                self.a_pr[self.count_pr as usize] =
                    out_qr * 3.0 - (out_br + out_gr + out_lr + out_vr) * 2.0;
                let mut out_ul: f64 = out_pl * 3.0
                    - (out_ql + out_rl + out_sl + out_tl) * 2.0
                    - self.a_ul[(self.count_ul + 1
                        - (if self.count_ul + 1 > DELAY_U {
                            DELAY_U + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                let mut out_ur: f64 = out_vr * 3.0
                    - (out_br + out_gr + out_lr + out_qr) * 2.0
                    - self.a_ur[(self.count_ur + 1
                        - (if self.count_ur + 1 > DELAY_U {
                            DELAY_U + 1
                        } else {
                            0
                        })) as usize]
                        * 0.6180339887498949;
                self.a_ul[self.count_ul as usize] = out_ul;
                out_ul *= 0.6180339887498949;
                self.a_ur[self.count_ur as usize] = out_ur;
                out_ur *= 0.6180339887498949;
                self.count_ul += 1;
                if self.count_ul < 0 || self.count_ul > DELAY_U {
                    self.count_ul = 0;
                }
                self.count_ur += 1;
                if self.count_ur < 0 || self.count_ur > DELAY_U {
                    self.count_ur = 0;
                }
                out_ul += self.a_ul[(self.count_ul
                    - (if self.count_ul > DELAY_U {
                        DELAY_U + 1
                    } else {
                        0
                    })) as usize];
                out_ur += self.a_ur[(self.count_ur
                    - (if self.count_ur > DELAY_U {
                        DELAY_U + 1
                    } else {
                        0
                    })) as usize];
                self.vib_bl = self.vib_al;
                self.vib_al = out_ul;
                self.vib_br = self.vib_ar;
                self.vib_ar = out_ur;
                self.vibrato_l += f64::from(self.noise.left) * 5e-14;
                if self.vibrato_l > std::f64::consts::PI * 2.0 {
                    self.vibrato_l -= std::f64::consts::PI * 2.0;
                }
                self.vibrato_r += f64::from(self.noise.right) * 5e-14;
                if self.vibrato_r > std::f64::consts::PI * 2.0 {
                    self.vibrato_r -= std::f64::consts::PI * 2.0;
                }
                let quad_l = f64::sin(self.vibrato_l) + 1.0;
                let quad_r = f64::sin(self.vibrato_r) + 1.0;
                if quad_l < 1.0 {
                    out_ul = out_ul * (1.0 - quad_l) + self.vib_al * quad_l;
                } else {
                    out_ul = self.vib_al * (1.0 - (quad_l - 1.0)) + self.vib_bl * (quad_l - 1.0);
                }
                if quad_r < 1.0 {
                    out_ur = out_ur * (1.0 - quad_r) + self.vib_ar * quad_r;
                } else {
                    out_ur = self.vib_ar * (1.0 - (quad_r - 1.0)) + self.vib_br * (quad_r - 1.0);
                }
                self.count_vl += 1;
                if self.count_vl < 0 || self.count_vl > DELAY_V {
                    self.count_vl = 0;
                }
                self.count_wl += 1;
                if self.count_wl < 0 || self.count_wl > DELAY_W {
                    self.count_wl = 0;
                }
                self.count_xl += 1;
                if self.count_xl < 0 || self.count_xl > DELAY_X {
                    self.count_xl = 0;
                }
                self.count_yl += 1;
                if self.count_yl < 0 || self.count_yl > DELAY_Y {
                    self.count_yl = 0;
                }
                self.count_ar += 1;
                if self.count_ar < 0 || self.count_ar > DELAY_A {
                    self.count_ar = 0;
                }
                self.count_fr += 1;
                if self.count_fr < 0 || self.count_fr > DELAY_F {
                    self.count_fr = 0;
                }
                self.count_kr += 1;
                if self.count_kr < 0 || self.count_kr > DELAY_K {
                    self.count_kr = 0;
                }
                self.count_pr += 1;
                if self.count_pr < 0 || self.count_pr > DELAY_P {
                    self.count_pr = 0;
                }
                let out_vl: f64 = self.a_vl[(self.count_vl
                    - (if self.count_vl > DELAY_V {
                        DELAY_V + 1
                    } else {
                        0
                    })) as usize];
                let out_wl: f64 = self.a_wl[(self.count_wl
                    - (if self.count_wl > DELAY_W {
                        DELAY_W + 1
                    } else {
                        0
                    })) as usize];
                let out_xl: f64 = self.a_xl[(self.count_xl
                    - (if self.count_xl > DELAY_X {
                        DELAY_X + 1
                    } else {
                        0
                    })) as usize];
                let out_yl: f64 = self.a_yl[(self.count_yl
                    - (if self.count_yl > DELAY_Y {
                        DELAY_Y + 1
                    } else {
                        0
                    })) as usize];
                let out_ar: f64 = self.a_ar[(self.count_ar
                    - (if self.count_ar > DELAY_A {
                        DELAY_A + 1
                    } else {
                        0
                    })) as usize];
                let out_fr: f64 = self.a_fr[(self.count_fr
                    - (if self.count_fr > DELAY_F {
                        DELAY_F + 1
                    } else {
                        0
                    })) as usize];
                let out_kr: f64 = self.a_kr[(self.count_kr
                    - (if self.count_kr > DELAY_K {
                        DELAY_K + 1
                    } else {
                        0
                    })) as usize];
                let out_pr: f64 = self.a_pr[(self.count_pr
                    - (if self.count_pr > DELAY_P {
                        DELAY_P + 1
                    } else {
                        0
                    })) as usize];
                self.feedback_er = out_ul * 3.0 - (out_vl + out_wl + out_xl + out_yl) * 2.0;
                self.feedback_al = out_ar * 3.0 - (out_fr + out_kr + out_pr + out_ur) * 2.0;
                {
                    let mut x: i32 = 0;
                    while x < 1 {
                        let mut slew: f64 = (self.feedback_al - self.pear_a[x as usize]
                            + self.pear_a[(x + 1) as usize])
                            * pear
                            * 0.5;
                        self.pear_a[x as usize] = {
                            self.feedback_al = pear * self.feedback_al
                                + (1.0 - pear)
                                    * (self.pear_a[x as usize] + self.pear_a[(x + 1) as usize]);
                            self.feedback_al
                        };
                        self.pear_a[(x + 1) as usize] = slew;
                        slew = (self.feedback_er - self.pear_a[(x + 2) as usize]
                            + self.pear_a[(x + 3) as usize])
                            * pear
                            * 0.5;
                        self.pear_a[(x + 2) as usize] = {
                            self.feedback_er = pear * self.feedback_er
                                + (1.0 - pear)
                                    * (self.pear_a[(x + 2) as usize]
                                        + self.pear_a[(x + 3) as usize]);
                            self.feedback_er
                        };
                        self.pear_a[(x + 3) as usize] = slew;
                        x = i32::wrapping_add(x, 4);
                    }
                }
                self.feedback_bl = out_vl * 3.0 - (out_ul + out_wl + out_xl + out_yl) * 2.0;
                self.feedback_jr = out_fr * 3.0 - (out_ar + out_kr + out_pr + out_ur) * 2.0;
                {
                    let mut x: i32 = 0;
                    while x < pear_stages {
                        let mut slew: f64 = (self.feedback_bl - self.pear_b[x as usize]
                            + self.pear_b[(x + 1) as usize])
                            * pear
                            * 0.5;
                        self.pear_b[x as usize] = {
                            self.feedback_bl = pear * self.feedback_bl
                                + (1.0 - pear)
                                    * (self.pear_b[x as usize] + self.pear_b[(x + 1) as usize]);
                            self.feedback_bl
                        };
                        self.pear_b[(x + 1) as usize] = slew;
                        slew = (self.feedback_jr - self.pear_b[(x + 2) as usize]
                            + self.pear_b[(x + 3) as usize])
                            * pear
                            * 0.5;
                        self.pear_b[(x + 2) as usize] = {
                            self.feedback_jr = pear * self.feedback_jr
                                + (1.0 - pear)
                                    * (self.pear_b[(x + 2) as usize]
                                        + self.pear_b[(x + 3) as usize]);
                            self.feedback_jr
                        };
                        self.pear_b[(x + 3) as usize] = slew;
                        x = i32::wrapping_add(x, 4);
                    }
                }
                self.feedback_cl = out_wl * 3.0 - (out_ul + out_vl + out_xl + out_yl) * 2.0;
                self.feedback_or = out_kr * 3.0 - (out_ar + out_fr + out_pr + out_ur) * 2.0;
                {
                    let mut x: i32 = 0;
                    while x < pear_stages {
                        let mut slew: f64 = (self.feedback_cl - self.pear_c[x as usize]
                            + self.pear_c[(x + 1) as usize])
                            * pear
                            * 0.5;
                        self.pear_c[x as usize] = {
                            self.feedback_cl = pear * self.feedback_cl
                                + (1.0 - pear)
                                    * (self.pear_c[x as usize] + self.pear_c[(x + 1) as usize]);
                            self.feedback_cl
                        };
                        self.pear_c[(x + 1) as usize] = slew;
                        slew = (self.feedback_or - self.pear_c[(x + 2) as usize]
                            + self.pear_c[(x + 3) as usize])
                            * pear
                            * 0.5;
                        self.pear_c[(x + 2) as usize] = {
                            self.feedback_or = pear * self.feedback_or
                                + (1.0 - pear)
                                    * (self.pear_c[(x + 2) as usize]
                                        + self.pear_c[(x + 3) as usize]);
                            self.feedback_or
                        };
                        self.pear_c[(x + 3) as usize] = slew;
                        x = i32::wrapping_add(x, 4);
                    }
                }
                self.feedback_dl = out_xl * 3.0 - (out_ul + out_vl + out_wl + out_yl) * 2.0;
                self.feedback_tr = out_pr * 3.0 - (out_ar + out_fr + out_kr + out_ur) * 2.0;
                {
                    let mut x: i32 = 0;
                    while x < pear_stages {
                        let mut slew: f64 = (self.feedback_dl - self.pear_d[x as usize]
                            + self.pear_d[(x + 1) as usize])
                            * pear
                            * 0.5;
                        self.pear_d[x as usize] = {
                            self.feedback_dl = pear * self.feedback_dl
                                + (1.0 - pear)
                                    * (self.pear_d[x as usize] + self.pear_d[(x + 1) as usize]);
                            self.feedback_dl
                        };
                        self.pear_d[(x + 1) as usize] = slew;
                        slew = (self.feedback_tr - self.pear_d[(x + 2) as usize]
                            + self.pear_d[(x + 3) as usize])
                            * pear
                            * 0.5;
                        self.pear_d[(x + 2) as usize] = {
                            self.feedback_tr = pear * self.feedback_tr
                                + (1.0 - pear)
                                    * (self.pear_d[(x + 2) as usize]
                                        + self.pear_d[(x + 3) as usize]);
                            self.feedback_tr
                        };
                        self.pear_d[(x + 3) as usize] = slew;
                        x = i32::wrapping_add(x, 4);
                    }
                }
                self.feedback_el = out_yl * 3.0 - (out_ul + out_vl + out_wl + out_xl) * 2.0;
                self.feedback_yr = out_ur * 3.0 - (out_ar + out_fr + out_kr + out_pr) * 2.0;
                {
                    let mut x: i32 = 0;
                    while x < pear_stages {
                        let mut slew: f64 = (self.feedback_el - self.pear_e[x as usize]
                            + self.pear_e[(x + 1) as usize])
                            * pear
                            * 0.5;
                        self.pear_e[x as usize] = {
                            self.feedback_el = pear * self.feedback_el
                                + (1.0 - pear)
                                    * (self.pear_e[x as usize] + self.pear_e[(x + 1) as usize]);
                            self.feedback_el
                        };
                        self.pear_e[(x + 1) as usize] = slew;
                        slew = (self.feedback_yr - self.pear_e[(x + 2) as usize]
                            + self.pear_e[(x + 3) as usize])
                            * pear
                            * 0.5;
                        self.pear_e[(x + 2) as usize] = {
                            self.feedback_yr = pear * self.feedback_yr
                                + (1.0 - pear)
                                    * (self.pear_e[(x + 2) as usize]
                                        + self.pear_e[(x + 3) as usize]);
                            self.feedback_yr
                        };
                        self.pear_e[(x + 3) as usize] = slew;
                        x = i32::wrapping_add(x, 4);
                    }
                }
                input_sample_l = (out_ul + out_vl + out_wl + out_xl + out_yl) * 0.0004;
                input_sample_r = (out_ar + out_fr + out_kr + out_pr + out_ur) * 0.0004;
                out_sample_l = input_sample_l * 0.00186;
                out_sample_r = input_sample_r * 0.00186;
                scale = 0.5 + f64::abs(out_sample_l * 0.5);
                out_sample_l = self.sb_al + f64::sin(self.sb_al - out_sample_l) * scale;
                self.sb_al = out_sample_l * scale;
                scale = 0.5 + f64::abs(out_sample_r * 0.5);
                out_sample_r = self.sb_ar + f64::sin(self.sb_ar - out_sample_r) * scale;
                self.sb_ar = out_sample_r * scale;
                scale = 0.5 + f64::abs(out_sample_l * 0.5);
                out_sample_l = self.sb_bl + f64::sin(self.sb_bl - out_sample_l) * scale;
                self.sb_bl = out_sample_l * scale;
                scale = 0.5 + f64::abs(out_sample_r * 0.5);
                out_sample_r = self.sb_br + f64::sin(self.sb_br - out_sample_r) * scale;
                self.sb_br = out_sample_r * scale;
                scale = 0.5 + f64::abs(out_sample_l * 0.5);
                out_sample_l = self.sb_cl + f64::sin(self.sb_cl - out_sample_l) * scale;
                self.sb_cl = out_sample_l * scale;
                scale = 0.5 + f64::abs(out_sample_r * 0.5);
                out_sample_r = self.sb_cr + f64::sin(self.sb_cr - out_sample_r) * scale;
                self.sb_cr = out_sample_r * scale;
                out_sample_l = -out_sample_l;
                out_sample_r = -out_sample_r;
                out_sample_l = out_sample_l.clamp(-0.25, 0.25);
                out_sample_r = out_sample_r.clamp(-0.25, 0.25);
                out_sample_l *= 32.0;
                out_sample_r *= 32.0;
                input_sample_l += out_sample_l;
                input_sample_r += out_sample_r;
                input_sample_l += early_reflections_l * 0.25;
                input_sample_r += early_reflections_r * 0.25;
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
            {
                let mut x: i32 = 0;
                while x < 1 {
                    let mut slew: f64 = (input_sample_l - self.pear_f[x as usize]
                        + self.pear_f[(x + 1) as usize])
                        * pear_scaled
                        * 0.5;
                    self.pear_f[x as usize] = {
                        input_sample_l = pear_scaled * input_sample_l
                            + (1.0 - pear_scaled)
                                * (self.pear_f[x as usize] + self.pear_f[(x + 1) as usize]);
                        input_sample_l
                    };
                    self.pear_f[(x + 1) as usize] = slew;
                    slew = (input_sample_r - self.pear_f[(x + 2) as usize]
                        + self.pear_f[(x + 3) as usize])
                        * pear_scaled
                        * 0.5;
                    self.pear_f[(x + 2) as usize] = {
                        input_sample_r = pear_scaled * input_sample_r
                            + (1.0 - pear_scaled)
                                * (self.pear_f[(x + 2) as usize] + self.pear_f[(x + 3) as usize]);
                        input_sample_r
                    };
                    self.pear_f[(x + 3) as usize] = slew;
                    x = i32::wrapping_add(x, 4);
                }
            }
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
