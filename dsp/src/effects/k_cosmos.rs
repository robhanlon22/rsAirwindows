//! kCosmos · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "kCosmos",
    "rskcsm",
    &[
        Parameter::new("Regen", 0.5),
        Parameter::new("Derez", 1.0),
        Parameter::new("Filter", 0.5),
        Parameter::new("EarlyRF", 0.5),
        Parameter::new("Predlay", 0.0),
        Parameter::new("Dry/Wet", 0.5),
    ],
);

const BEZ_AL: usize = 0;
const BEZ_AR: usize = 1;
const BEZ_BL: usize = 2;
const BEZ_BR: usize = 3;
const BEZ_CL: usize = 4;
const BEZ_CR: usize = 5;
const BEZ_IN_L: usize = 6;
const BEZ_IN_R: usize = 7;
const BEZ_SAMP_L: usize = 10;
const BEZ_SAMP_R: usize = 11;
const BEZ_CYCLE: usize = 12;
const PREDELAY: i32 = 15000;
const DELAY_A: i32 = 857;
const DELAY_B: i32 = 1433;
const DELAY_C: i32 = 1597;
const DELAY_D: i32 = 1789;
const DELAY_E: i32 = 1987;
const DELAY_F: i32 = 373;
const DELAY_G: i32 = 883;
const DELAY_H: i32 = 1471;
const DELAY_I: i32 = 1601;
const DELAY_J: i32 = 1973;
const DELAY_K: i32 = 191;
const DELAY_L: i32 = 397;
const DELAY_M: i32 = 941;
const DELAY_N: i32 = 1483;
const DELAY_O: i32 = 1663;
const DELAY_P: i32 = 149;
const DELAY_Q: i32 = 227;
const DELAY_R: i32 = 593;
const DELAY_S: i32 = 1061;
const DELAY_T: i32 = 1549;
const DELAY_U: i32 = 137;
const DELAY_V: i32 = 167;
const DELAY_W: i32 = 313;
const DELAY_X: i32 = 641;
const DELAY_Y: i32 = 1153;
#[derive(Debug)]
struct State {
    e_al: Box<[f64]>,
    e_bl: Box<[f64]>,
    e_cl: Box<[f64]>,
    e_dl: Box<[f64]>,
    e_el: Box<[f64]>,
    e_fl: Box<[f64]>,
    e_gl: Box<[f64]>,
    e_hl: Box<[f64]>,
    e_il: Box<[f64]>,
    e_jl: Box<[f64]>,
    e_kl: Box<[f64]>,
    e_ll: Box<[f64]>,
    e_ml: Box<[f64]>,
    e_nl: Box<[f64]>,
    e_ol: Box<[f64]>,
    e_pl: Box<[f64]>,
    e_ql: Box<[f64]>,
    e_rl: Box<[f64]>,
    e_sl: Box<[f64]>,
    e_tl: Box<[f64]>,
    e_ul: Box<[f64]>,
    e_vl: Box<[f64]>,
    e_wl: Box<[f64]>,
    e_xl: Box<[f64]>,
    e_yl: Box<[f64]>,
    e_ar: Box<[f64]>,
    e_br: Box<[f64]>,
    e_cr: Box<[f64]>,
    e_dr: Box<[f64]>,
    e_er: Box<[f64]>,
    e_fr: Box<[f64]>,
    e_gr: Box<[f64]>,
    e_hr: Box<[f64]>,
    e_ir: Box<[f64]>,
    e_jr: Box<[f64]>,
    e_kr: Box<[f64]>,
    e_lr: Box<[f64]>,
    e_mr: Box<[f64]>,
    e_nr: Box<[f64]>,
    e_or: Box<[f64]>,
    e_pr: Box<[f64]>,
    e_qr: Box<[f64]>,
    e_rr: Box<[f64]>,
    e_sr: Box<[f64]>,
    e_tr: Box<[f64]>,
    e_ur: Box<[f64]>,
    e_vr: Box<[f64]>,
    e_wr: Box<[f64]>,
    e_xr: Box<[f64]>,
    e_yr: Box<[f64]>,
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
    a_pl: Box<[f64]>,
    a_ql: Box<[f64]>,
    a_rl: Box<[f64]>,
    a_sl: Box<[f64]>,
    a_tl: Box<[f64]>,
    a_ul: Box<[f64]>,
    a_vl: Box<[f64]>,
    a_wl: Box<[f64]>,
    a_xl: Box<[f64]>,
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
    a_pr: Box<[f64]>,
    a_qr: Box<[f64]>,
    a_rr: Box<[f64]>,
    a_sr: Box<[f64]>,
    a_tr: Box<[f64]>,
    a_ur: Box<[f64]>,
    a_vr: Box<[f64]>,
    a_wr: Box<[f64]>,
    a_xr: Box<[f64]>,
    a_yr: Box<[f64]>,
    a_zl: Box<[f64]>,
    a_zr: Box<[f64]>,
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
    bez: [f64; 13],
    fir_buffer_l: Box<[f64]>,
    fir_buffer_r: Box<[f64]>,
    fir_position: i32,
    early_reflection_l: f64,
    early_reflection_r: f64,
    prev_al: f64,
    prev_bl: f64,
    prev_cl: f64,
    prev_dl: f64,
    prev_el: f64,
    prev_er: f64,
    prev_jr: f64,
    prev_or: f64,
    prev_tr: f64,
    prev_yr: f64,
    derez_a: f64,
    derez_b: f64,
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
            e_al: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_al), 0.0, 862),
            e_bl: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_bl), 0.0, 1438),
            e_cl: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_cl), 0.0, 1602),
            e_dl: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_dl), 0.0, 1794),
            e_el: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_el), 0.0, 1992),
            e_fl: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_fl), 0.0, 378),
            e_gl: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_gl), 0.0, 888),
            e_hl: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_hl), 0.0, 1476),
            e_il: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_il), 0.0, 1606),
            e_jl: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_jl), 0.0, 1978),
            e_kl: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_kl), 0.0, 196),
            e_ll: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_ll), 0.0, 402),
            e_ml: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_ml), 0.0, 946),
            e_nl: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_nl), 0.0, 1488),
            e_ol: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_ol), 0.0, 1668),
            e_pl: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_pl), 0.0, 154),
            e_ql: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_ql), 0.0, 232),
            e_rl: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_rl), 0.0, 598),
            e_sl: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_sl), 0.0, 1066),
            e_tl: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_tl), 0.0, 1554),
            e_ul: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_ul), 0.0, 142),
            e_vl: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_vl), 0.0, 172),
            e_wl: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_wl), 0.0, 318),
            e_xl: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_xl), 0.0, 646),
            e_yl: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_yl), 0.0, 1158),
            e_ar: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_ar), 0.0, 862),
            e_br: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_br), 0.0, 1438),
            e_cr: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_cr), 0.0, 1602),
            e_dr: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_dr), 0.0, 1794),
            e_er: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_er), 0.0, 1992),
            e_fr: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_fr), 0.0, 378),
            e_gr: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_gr), 0.0, 888),
            e_hr: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_hr), 0.0, 1476),
            e_ir: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_ir), 0.0, 1606),
            e_jr: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_jr), 0.0, 1978),
            e_kr: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_kr), 0.0, 196),
            e_lr: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_lr), 0.0, 402),
            e_mr: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_mr), 0.0, 946),
            e_nr: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_nr), 0.0, 1488),
            e_or: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_or), 0.0, 1668),
            e_pr: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_pr), 0.0, 154),
            e_qr: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_qr), 0.0, 232),
            e_rr: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_rr), 0.0, 598),
            e_sr: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_sr), 0.0, 1066),
            e_tr: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_tr), 0.0, 1554),
            e_ur: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_ur), 0.0, 142),
            e_vr: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_vr), 0.0, 172),
            e_wr: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_wr), 0.0, 318),
            e_xr: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_xr), 0.0, 646),
            e_yr: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_yr), 0.0, 1158),
            a_al: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_al), 0.0, 862),
            a_bl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_bl), 0.0, 1438),
            a_cl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_cl), 0.0, 1602),
            a_dl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_dl), 0.0, 1794),
            a_el: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_el), 0.0, 1992),
            a_fl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_fl), 0.0, 378),
            a_gl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_gl), 0.0, 888),
            a_hl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_hl), 0.0, 1476),
            a_il: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_il), 0.0, 1606),
            a_jl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_jl), 0.0, 1978),
            a_kl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_kl), 0.0, 196),
            a_ll: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ll), 0.0, 402),
            a_ml: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ml), 0.0, 946),
            a_nl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_nl), 0.0, 1488),
            a_ol: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ol), 0.0, 1668),
            a_pl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_pl), 0.0, 154),
            a_ql: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ql), 0.0, 232),
            a_rl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_rl), 0.0, 598),
            a_sl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_sl), 0.0, 1066),
            a_tl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_tl), 0.0, 1554),
            a_ul: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ul), 0.0, 142),
            a_vl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_vl), 0.0, 172),
            a_wl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_wl), 0.0, 318),
            a_xl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_xl), 0.0, 646),
            a_yl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_yl), 0.0, 1158),
            a_ar: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ar), 0.0, 862),
            a_br: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_br), 0.0, 1438),
            a_cr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_cr), 0.0, 1602),
            a_dr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_dr), 0.0, 1794),
            a_er: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_er), 0.0, 1992),
            a_fr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_fr), 0.0, 378),
            a_gr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_gr), 0.0, 888),
            a_hr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_hr), 0.0, 1476),
            a_ir: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ir), 0.0, 1606),
            a_jr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_jr), 0.0, 1978),
            a_kr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_kr), 0.0, 196),
            a_lr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_lr), 0.0, 402),
            a_mr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_mr), 0.0, 946),
            a_nr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_nr), 0.0, 1488),
            a_or: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_or), 0.0, 1668),
            a_pr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_pr), 0.0, 154),
            a_qr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_qr), 0.0, 232),
            a_rr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_rr), 0.0, 598),
            a_sr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_sr), 0.0, 1066),
            a_tr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_tr), 0.0, 1554),
            a_ur: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ur), 0.0, 142),
            a_vr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_vr), 0.0, 172),
            a_wr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_wr), 0.0, 318),
            a_xr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_xr), 0.0, 646),
            a_yr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_yr), 0.0, 1158),
            a_zl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_zl), 0.0, 15005),
            a_zr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_zr), 0.0, 15005),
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
            bez: [0.0; 13],
            fir_buffer_l: crate::buffer(
                old.as_deref_mut().map(|s| &mut s.fir_buffer_l),
                0.0,
                32768,
            ),
            fir_buffer_r: crate::buffer(old.map(|s| &mut s.fir_buffer_r), 0.0, 32768),
            fir_position: 0,
            early_reflection_l: 0.0,
            early_reflection_r: 0.0,
            prev_al: 0.0,
            prev_bl: 0.0,
            prev_cl: 0.0,
            prev_dl: 0.0,
            prev_el: 0.0,
            prev_er: 0.0,
            prev_jr: 0.0,
            prev_or: 0.0,
            prev_tr: 0.0,
            prev_yr: 0.0,
            derez_a: 0.0,
            derez_b: 0.0,
            noise: crate::noise::Stereo::default(),
        };
        state.bez[BEZ_CYCLE] = 1.0;
        state.derez_b = 0.0;
        state.derez_a = state.derez_b;
        state
    }
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_regen, control_derez, control_filter, control_early_rf, control_predlay, control_dry_wet] =
            params;
        let mut sample_frames = left.len() as i32;
        let in_frames_to_process: i32 = sample_frames;
        let overallscale = crate::math::scale(sample_rate);
        let regen_max: f64 = (1.0 - f64::powf(1.0 - f64::from(control_regen), 3.0)) * 0.000321;
        let mut feedback_sum: f64 = 0.0;
        let apply_cream: bool = f64::from(control_derez) > 0.9999;
        let remainder: f64 = (overallscale - 1.0) * 0.0375;
        self.derez_a = self.derez_b;
        self.derez_b = f64::from(control_derez) / overallscale;
        if apply_cream {
            self.derez_b = 1.0 / f64::from((1.0 / self.derez_b) as i32);
        } else {
            self.derez_b /= 2.0 / f64::powf(overallscale, 0.5 - remainder);
        }
        self.derez_b = self.derez_b.clamp(0.0005, 1.0);
        let mut freq = f64::from(control_filter) * std::f64::consts::FRAC_PI_2;
        if freq < 0.5 {
            freq = 0.5;
        }
        let apply_avg: bool = f64::from(control_filter) < 1.0;
        let early_loudness = f64::from(control_early_rf);
        let adj_predelay: i32 =
            (f64::from(PREDELAY as f32 * control_predlay) * self.derez_b) as i32;
        let wet = f64::from(control_dry_wet);
        let mut fir: [f64; 74] = [0.0; 74];
        fir[36] = 1.0;
        for fip in 0i32..36 {
            fir[fip as usize] = f64::from(fip - 36) * freq;
            fir[fip as usize] = f64::sin(fir[fip as usize]) / fir[fip as usize];
        }
        {
            let mut fip: i32 = 37;
            while fip < 72 {
                fir[fip as usize] = f64::from(fip - 36) * freq;
                fir[fip as usize] = f64::sin(fir[fip as usize]) / fir[fip as usize];
                fip += 1;
            }
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            sample_frames -= 1;
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            let temp: f64 = f64::from(sample_frames) / f64::from(in_frames_to_process);
            let derez: f64 = self.derez_a * temp + self.derez_b * (1.0 - temp);
            self.bez[BEZ_CYCLE] += derez;
            self.bez[BEZ_SAMP_L] += (input_sample_l + self.bez[BEZ_IN_L]) * derez;
            self.bez[BEZ_SAMP_R] += (input_sample_r + self.bez[BEZ_IN_R]) * derez;
            self.bez[BEZ_IN_L] = input_sample_l;
            self.bez[BEZ_IN_R] = input_sample_r;
            if self.bez[BEZ_CYCLE] > 1.0 {
                if apply_cream {
                    self.bez[BEZ_CYCLE] = 0.0;
                } else {
                    self.bez[BEZ_CYCLE] -= 1.0;
                }
                self.a_zl[self.count_z as usize] = self.bez[BEZ_SAMP_L];
                self.a_zr[self.count_z as usize] = self.bez[BEZ_SAMP_R];
                self.count_z += 1;
                if self.count_z < 0 || self.count_z > adj_predelay {
                    self.count_z = 0;
                }
                self.bez[BEZ_SAMP_L] = self.a_zl[(self.count_z
                    - (if self.count_z > adj_predelay {
                        adj_predelay + 1
                    } else {
                        0
                    })) as usize];
                self.bez[BEZ_SAMP_R] = self.a_zr[(self.count_z
                    - (if self.count_z > adj_predelay {
                        adj_predelay + 1
                    } else {
                        0
                    })) as usize];
                self.e_al[self.count_al as usize] = self.bez[BEZ_SAMP_L];
                self.e_bl[self.count_bl as usize] = self.bez[BEZ_SAMP_L];
                self.e_cl[self.count_cl as usize] = self.bez[BEZ_SAMP_L];
                self.e_dl[self.count_dl as usize] = self.bez[BEZ_SAMP_L];
                self.e_el[self.count_el as usize] = self.bez[BEZ_SAMP_L];
                self.e_er[self.count_er as usize] = self.bez[BEZ_SAMP_R];
                self.e_jr[self.count_jr as usize] = self.bez[BEZ_SAMP_R];
                self.e_or[self.count_or as usize] = self.bez[BEZ_SAMP_R];
                self.e_tr[self.count_tr as usize] = self.bez[BEZ_SAMP_R];
                self.e_yr[self.count_yr as usize] = self.bez[BEZ_SAMP_R];
                if self.fir_position < 0 || self.fir_position > 32767 {
                    self.fir_position = 32767;
                }
                let firp: i32 = self.fir_position;
                self.fir_buffer_l[firp as usize] = self.early_reflection_l;
                self.early_reflection_l = 0.0;
                self.fir_buffer_r[firp as usize] = self.early_reflection_r;
                self.early_reflection_r = 0.0;
                if firp + 72 < 32767 {
                    {
                        let mut fip: i32 = 1;
                        while fip < 72 {
                            self.early_reflection_l +=
                                self.fir_buffer_l[(firp + fip) as usize] * fir[fip as usize];
                            self.early_reflection_r +=
                                self.fir_buffer_r[(firp + fip) as usize] * fir[fip as usize];
                            fip += 1;
                        }
                    }
                } else {
                    {
                        let mut fip: i32 = 1;
                        while fip < 72 {
                            self.early_reflection_l += self.fir_buffer_l[(firp + fip
                                - (if firp + fip > 32767 { 32768 } else { 0 }))
                                as usize]
                                * fir[fip as usize];
                            self.early_reflection_r += self.fir_buffer_r[(firp + fip
                                - (if firp + fip > 32767 { 32768 } else { 0 }))
                                as usize]
                                * fir[fip as usize];
                            fip += 1;
                        }
                    }
                }
                self.early_reflection_l *= 0.25;
                self.early_reflection_r *= 0.25;
                self.early_reflection_l *= f64::sqrt(freq);
                self.early_reflection_r *= f64::sqrt(freq);
                self.fir_position -= 1;
                feedback_sum *= 1e-05;
                feedback_sum += f64::abs(self.early_reflection_l);
                feedback_sum += f64::abs(self.early_reflection_r);
                feedback_sum *= 3e-05;
                let mut regen: f64 = f64::max(regen_max - feedback_sum, 0.0);
                if apply_avg {
                    regen *= 0.5;
                } else {
                    self.prev_al = {
                        self.prev_bl = {
                            self.prev_cl = {
                                self.prev_el = 0.0;
                                self.prev_dl = self.prev_el;
                                self.prev_dl
                            };
                            self.prev_cl
                        };
                        self.prev_bl
                    };
                    self.prev_er = {
                        self.prev_jr = {
                            self.prev_or = {
                                self.prev_yr = 0.0;
                                self.prev_tr = self.prev_yr;
                                self.prev_tr
                            };
                            self.prev_or
                        };
                        self.prev_jr
                    };
                }
                self.a_al[self.count_al as usize] =
                    self.early_reflection_l + (self.feedback_al + self.prev_al) * regen;
                self.a_bl[self.count_bl as usize] =
                    self.early_reflection_l + (self.feedback_bl + self.prev_bl) * regen;
                self.a_cl[self.count_cl as usize] =
                    self.early_reflection_l + (self.feedback_cl + self.prev_cl) * regen;
                self.a_dl[self.count_dl as usize] =
                    self.early_reflection_l + (self.feedback_dl + self.prev_dl) * regen;
                self.a_el[self.count_el as usize] =
                    self.early_reflection_l + (self.feedback_el + self.prev_el) * regen;
                self.a_er[self.count_er as usize] =
                    self.early_reflection_r + (self.feedback_er + self.prev_er) * regen;
                self.a_jr[self.count_jr as usize] =
                    self.early_reflection_r + (self.feedback_jr + self.prev_jr) * regen;
                self.a_or[self.count_or as usize] =
                    self.early_reflection_r + (self.feedback_or + self.prev_or) * regen;
                self.a_tr[self.count_tr as usize] =
                    self.early_reflection_r + (self.feedback_tr + self.prev_tr) * regen;
                self.a_yr[self.count_yr as usize] =
                    self.early_reflection_r + (self.feedback_yr + self.prev_yr) * regen;
                self.prev_al = self.feedback_al;
                self.prev_bl = self.feedback_bl;
                self.prev_cl = self.feedback_cl;
                self.prev_dl = self.feedback_dl;
                self.prev_el = self.feedback_el;
                self.prev_er = self.feedback_er;
                self.prev_jr = self.feedback_jr;
                self.prev_or = self.feedback_or;
                self.prev_tr = self.feedback_tr;
                self.prev_yr = self.feedback_yr;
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
                let early_al: f64 = self.e_al[(self.count_al
                    - (if self.count_al > DELAY_A {
                        DELAY_A + 1
                    } else {
                        0
                    })) as usize];
                let early_bl: f64 = self.e_bl[(self.count_bl
                    - (if self.count_bl > DELAY_B {
                        DELAY_B + 1
                    } else {
                        0
                    })) as usize];
                let early_cl: f64 = self.e_cl[(self.count_cl
                    - (if self.count_cl > DELAY_C {
                        DELAY_C + 1
                    } else {
                        0
                    })) as usize];
                let early_dl: f64 = self.e_dl[(self.count_dl
                    - (if self.count_dl > DELAY_D {
                        DELAY_D + 1
                    } else {
                        0
                    })) as usize];
                let early_el: f64 = self.e_el[(self.count_el
                    - (if self.count_el > DELAY_E {
                        DELAY_E + 1
                    } else {
                        0
                    })) as usize];
                let early_er: f64 = self.e_er[(self.count_er
                    - (if self.count_er > DELAY_E {
                        DELAY_E + 1
                    } else {
                        0
                    })) as usize];
                let early_jr: f64 = self.e_jr[(self.count_jr
                    - (if self.count_jr > DELAY_J {
                        DELAY_J + 1
                    } else {
                        0
                    })) as usize];
                let early_or: f64 = self.e_or[(self.count_or
                    - (if self.count_or > DELAY_O {
                        DELAY_O + 1
                    } else {
                        0
                    })) as usize];
                let early_tr: f64 = self.e_tr[(self.count_tr
                    - (if self.count_tr > DELAY_T {
                        DELAY_T + 1
                    } else {
                        0
                    })) as usize];
                let early_yr: f64 = self.e_yr[(self.count_yr
                    - (if self.count_yr > DELAY_Y {
                        DELAY_Y + 1
                    } else {
                        0
                    })) as usize];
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
                self.e_fl[self.count_fl as usize] =
                    early_al * 3.0 - (early_bl + early_cl + early_dl + early_el) * 2.0;
                self.e_gl[self.count_gl as usize] =
                    early_bl * 3.0 - (early_al + early_cl + early_dl + early_el) * 2.0;
                self.e_hl[self.count_hl as usize] =
                    early_cl * 3.0 - (early_al + early_bl + early_dl + early_el) * 2.0;
                self.e_il[self.count_il as usize] =
                    early_dl * 3.0 - (early_al + early_bl + early_cl + early_el) * 2.0;
                self.e_jl[self.count_jl as usize] =
                    early_el * 3.0 - (early_al + early_bl + early_cl + early_dl) * 2.0;
                self.e_dr[self.count_dr as usize] =
                    early_er * 3.0 - (early_jr + early_or + early_tr + early_yr) * 2.0;
                self.e_ir[self.count_ir as usize] =
                    early_jr * 3.0 - (early_er + early_or + early_tr + early_yr) * 2.0;
                self.e_nr[self.count_nr as usize] =
                    early_or * 3.0 - (early_er + early_jr + early_tr + early_yr) * 2.0;
                self.e_sr[self.count_sr as usize] =
                    early_tr * 3.0 - (early_er + early_jr + early_or + early_yr) * 2.0;
                self.e_xr[self.count_xr as usize] =
                    early_yr * 3.0 - (early_er + early_jr + early_or + early_tr) * 2.0;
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
                let early_fl: f64 = self.e_fl[(self.count_fl
                    - (if self.count_fl > DELAY_F {
                        DELAY_F + 1
                    } else {
                        0
                    })) as usize];
                let early_gl: f64 = self.e_gl[(self.count_gl
                    - (if self.count_gl > DELAY_G {
                        DELAY_G + 1
                    } else {
                        0
                    })) as usize];
                let early_hl: f64 = self.e_hl[(self.count_hl
                    - (if self.count_hl > DELAY_H {
                        DELAY_H + 1
                    } else {
                        0
                    })) as usize];
                let early_il: f64 = self.e_il[(self.count_il
                    - (if self.count_il > DELAY_I {
                        DELAY_I + 1
                    } else {
                        0
                    })) as usize];
                let early_jl: f64 = self.e_jl[(self.count_jl
                    - (if self.count_jl > DELAY_J {
                        DELAY_J + 1
                    } else {
                        0
                    })) as usize];
                let early_dr: f64 = self.e_dr[(self.count_dr
                    - (if self.count_dr > DELAY_D {
                        DELAY_D + 1
                    } else {
                        0
                    })) as usize];
                let early_ir: f64 = self.e_ir[(self.count_ir
                    - (if self.count_ir > DELAY_I {
                        DELAY_I + 1
                    } else {
                        0
                    })) as usize];
                let early_nr: f64 = self.e_nr[(self.count_nr
                    - (if self.count_nr > DELAY_N {
                        DELAY_N + 1
                    } else {
                        0
                    })) as usize];
                let early_sr: f64 = self.e_sr[(self.count_sr
                    - (if self.count_sr > DELAY_S {
                        DELAY_S + 1
                    } else {
                        0
                    })) as usize];
                let early_xr: f64 = self.e_xr[(self.count_xr
                    - (if self.count_xr > DELAY_X {
                        DELAY_X + 1
                    } else {
                        0
                    })) as usize];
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
                self.e_kl[self.count_kl as usize] =
                    early_fl * 3.0 - (early_gl + early_hl + early_il + early_jl) * 2.0;
                self.e_ll[self.count_ll as usize] =
                    early_gl * 3.0 - (early_fl + early_hl + early_il + early_jl) * 2.0;
                self.e_ml[self.count_ml as usize] =
                    early_hl * 3.0 - (early_fl + early_gl + early_il + early_jl) * 2.0;
                self.e_nl[self.count_nl as usize] =
                    early_il * 3.0 - (early_fl + early_gl + early_hl + early_jl) * 2.0;
                self.e_ol[self.count_ol as usize] =
                    early_jl * 3.0 - (early_fl + early_gl + early_hl + early_il) * 2.0;
                self.e_cr[self.count_cr as usize] =
                    early_dr * 3.0 - (early_ir + early_nr + early_sr + early_xr) * 2.0;
                self.e_hr[self.count_hr as usize] =
                    early_ir * 3.0 - (early_dr + early_nr + early_sr + early_xr) * 2.0;
                self.e_mr[self.count_mr as usize] =
                    early_nr * 3.0 - (early_dr + early_ir + early_sr + early_xr) * 2.0;
                self.e_rr[self.count_rr as usize] =
                    early_sr * 3.0 - (early_dr + early_ir + early_nr + early_xr) * 2.0;
                self.e_wr[self.count_wr as usize] =
                    early_xr * 3.0 - (early_dr + early_ir + early_nr + early_sr) * 2.0;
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
                let early_kl: f64 = self.e_kl[(self.count_kl
                    - (if self.count_kl > DELAY_K {
                        DELAY_K + 1
                    } else {
                        0
                    })) as usize];
                let early_ll: f64 = self.e_ll[(self.count_ll
                    - (if self.count_ll > DELAY_L {
                        DELAY_L + 1
                    } else {
                        0
                    })) as usize];
                let early_ml: f64 = self.e_ml[(self.count_ml
                    - (if self.count_ml > DELAY_M {
                        DELAY_M + 1
                    } else {
                        0
                    })) as usize];
                let early_nl: f64 = self.e_nl[(self.count_nl
                    - (if self.count_nl > DELAY_N {
                        DELAY_N + 1
                    } else {
                        0
                    })) as usize];
                let early_ol: f64 = self.e_ol[(self.count_ol
                    - (if self.count_ol > DELAY_O {
                        DELAY_O + 1
                    } else {
                        0
                    })) as usize];
                let early_cr: f64 = self.e_cr[(self.count_cr
                    - (if self.count_cr > DELAY_C {
                        DELAY_C + 1
                    } else {
                        0
                    })) as usize];
                let early_hr: f64 = self.e_hr[(self.count_hr
                    - (if self.count_hr > DELAY_H {
                        DELAY_H + 1
                    } else {
                        0
                    })) as usize];
                let early_mr: f64 = self.e_mr[(self.count_mr
                    - (if self.count_mr > DELAY_M {
                        DELAY_M + 1
                    } else {
                        0
                    })) as usize];
                let early_rr: f64 = self.e_rr[(self.count_rr
                    - (if self.count_rr > DELAY_R {
                        DELAY_R + 1
                    } else {
                        0
                    })) as usize];
                let early_wr: f64 = self.e_wr[(self.count_wr
                    - (if self.count_wr > DELAY_W {
                        DELAY_W + 1
                    } else {
                        0
                    })) as usize];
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
                self.e_pl[self.count_pl as usize] =
                    early_kl * 3.0 - (early_ll + early_ml + early_nl + early_ol) * 2.0;
                self.e_ql[self.count_ql as usize] =
                    early_ll * 3.0 - (early_kl + early_ml + early_nl + early_ol) * 2.0;
                self.e_rl[self.count_rl as usize] =
                    early_ml * 3.0 - (early_kl + early_ll + early_nl + early_ol) * 2.0;
                self.e_sl[self.count_sl as usize] =
                    early_nl * 3.0 - (early_kl + early_ll + early_ml + early_ol) * 2.0;
                self.e_tl[self.count_tl as usize] =
                    early_ol * 3.0 - (early_kl + early_ll + early_ml + early_nl) * 2.0;
                self.e_br[self.count_br as usize] =
                    early_cr * 3.0 - (early_hr + early_mr + early_rr + early_wr) * 2.0;
                self.e_gr[self.count_gr as usize] =
                    early_hr * 3.0 - (early_cr + early_mr + early_rr + early_wr) * 2.0;
                self.e_lr[self.count_lr as usize] =
                    early_mr * 3.0 - (early_cr + early_hr + early_rr + early_wr) * 2.0;
                self.e_qr[self.count_qr as usize] =
                    early_rr * 3.0 - (early_cr + early_hr + early_mr + early_wr) * 2.0;
                self.e_vr[self.count_vr as usize] =
                    early_wr * 3.0 - (early_cr + early_hr + early_mr + early_rr) * 2.0;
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
                let early_pl: f64 = self.e_pl[(self.count_pl
                    - (if self.count_pl > DELAY_P {
                        DELAY_P + 1
                    } else {
                        0
                    })) as usize];
                let early_ql: f64 = self.e_ql[(self.count_ql
                    - (if self.count_ql > DELAY_Q {
                        DELAY_Q + 1
                    } else {
                        0
                    })) as usize];
                let early_rl: f64 = self.e_rl[(self.count_rl
                    - (if self.count_rl > DELAY_R {
                        DELAY_R + 1
                    } else {
                        0
                    })) as usize];
                let early_sl: f64 = self.e_sl[(self.count_sl
                    - (if self.count_sl > DELAY_S {
                        DELAY_S + 1
                    } else {
                        0
                    })) as usize];
                let early_tl: f64 = self.e_tl[(self.count_tl
                    - (if self.count_tl > DELAY_T {
                        DELAY_T + 1
                    } else {
                        0
                    })) as usize];
                let early_br: f64 = self.e_br[(self.count_br
                    - (if self.count_br > DELAY_B {
                        DELAY_B + 1
                    } else {
                        0
                    })) as usize];
                let early_gr: f64 = self.e_gr[(self.count_gr
                    - (if self.count_gr > DELAY_G {
                        DELAY_G + 1
                    } else {
                        0
                    })) as usize];
                let early_lr: f64 = self.e_lr[(self.count_lr
                    - (if self.count_lr > DELAY_L {
                        DELAY_L + 1
                    } else {
                        0
                    })) as usize];
                let early_qr: f64 = self.e_qr[(self.count_qr
                    - (if self.count_qr > DELAY_Q {
                        DELAY_Q + 1
                    } else {
                        0
                    })) as usize];
                let early_vr: f64 = self.e_vr[(self.count_vr
                    - (if self.count_vr > DELAY_V {
                        DELAY_V + 1
                    } else {
                        0
                    })) as usize];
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
                self.e_ul[self.count_ul as usize] =
                    early_pl * 3.0 - (early_ql + early_rl + early_sl + early_tl) * 2.0;
                self.e_vl[self.count_vl as usize] =
                    early_ql * 3.0 - (early_pl + early_rl + early_sl + early_tl) * 2.0;
                self.e_wl[self.count_wl as usize] =
                    early_rl * 3.0 - (early_pl + early_ql + early_sl + early_tl) * 2.0;
                self.e_xl[self.count_xl as usize] =
                    early_sl * 3.0 - (early_pl + early_ql + early_rl + early_tl) * 2.0;
                self.e_yl[self.count_yl as usize] =
                    early_tl * 3.0 - (early_pl + early_ql + early_rl + early_sl) * 2.0;
                self.e_ar[self.count_ar as usize] =
                    early_br * 3.0 - (early_gr + early_lr + early_qr + early_vr) * 2.0;
                self.e_fr[self.count_fr as usize] =
                    early_gr * 3.0 - (early_br + early_lr + early_qr + early_vr) * 2.0;
                self.e_kr[self.count_kr as usize] =
                    early_lr * 3.0 - (early_br + early_gr + early_qr + early_vr) * 2.0;
                self.e_pr[self.count_pr as usize] =
                    early_qr * 3.0 - (early_br + early_gr + early_lr + early_vr) * 2.0;
                self.e_ur[self.count_ur as usize] =
                    early_vr * 3.0 - (early_br + early_gr + early_lr + early_qr) * 2.0;
                self.a_ul[self.count_ul as usize] =
                    out_pl * 3.0 - (out_ql + out_rl + out_sl + out_tl) * 2.0;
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
                self.a_ur[self.count_ur as usize] =
                    out_vr * 3.0 - (out_br + out_gr + out_lr + out_qr) * 2.0;
                self.count_ul += 1;
                if self.count_ul < 0 || self.count_ul > DELAY_U {
                    self.count_ul = 0;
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
                self.count_ur += 1;
                if self.count_ur < 0 || self.count_ur > DELAY_U {
                    self.count_ur = 0;
                }
                let early_ul: f64 = self.e_ul[(self.count_ul
                    - (if self.count_ul > DELAY_U {
                        DELAY_U + 1
                    } else {
                        0
                    })) as usize];
                let early_vl: f64 = self.e_vl[(self.count_vl
                    - (if self.count_vl > DELAY_V {
                        DELAY_V + 1
                    } else {
                        0
                    })) as usize];
                let early_wl: f64 = self.e_wl[(self.count_wl
                    - (if self.count_wl > DELAY_W {
                        DELAY_W + 1
                    } else {
                        0
                    })) as usize];
                let early_xl: f64 = self.e_xl[(self.count_xl
                    - (if self.count_xl > DELAY_X {
                        DELAY_X + 1
                    } else {
                        0
                    })) as usize];
                let early_yl: f64 = self.e_yl[(self.count_yl
                    - (if self.count_yl > DELAY_Y {
                        DELAY_Y + 1
                    } else {
                        0
                    })) as usize];
                let early_ar: f64 = self.e_ar[(self.count_ar
                    - (if self.count_ar > DELAY_A {
                        DELAY_A + 1
                    } else {
                        0
                    })) as usize];
                let early_fr: f64 = self.e_fr[(self.count_fr
                    - (if self.count_fr > DELAY_F {
                        DELAY_F + 1
                    } else {
                        0
                    })) as usize];
                let early_kr: f64 = self.e_kr[(self.count_kr
                    - (if self.count_kr > DELAY_K {
                        DELAY_K + 1
                    } else {
                        0
                    })) as usize];
                let early_pr: f64 = self.e_pr[(self.count_pr
                    - (if self.count_pr > DELAY_P {
                        DELAY_P + 1
                    } else {
                        0
                    })) as usize];
                let early_ur: f64 = self.e_ur[(self.count_ur
                    - (if self.count_ur > DELAY_U {
                        DELAY_U + 1
                    } else {
                        0
                    })) as usize];
                let out_ul: f64 = self.a_ul[(self.count_ul
                    - (if self.count_ul > DELAY_U {
                        DELAY_U + 1
                    } else {
                        0
                    })) as usize];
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
                let out_ur: f64 = self.a_ur[(self.count_ur
                    - (if self.count_ur > DELAY_U {
                        DELAY_U + 1
                    } else {
                        0
                    })) as usize];
                self.early_reflection_l =
                    (early_ul + early_vl + early_wl + early_xl + early_yl) * 0.0008;
                self.early_reflection_r =
                    (early_ar + early_fr + early_kr + early_pr + early_ur) * 0.0008;
                self.feedback_al = out_ar * 3.0 - (out_fr + out_kr + out_pr + out_ur) * 2.0;
                feedback_sum = f64::abs(self.feedback_al);
                self.feedback_er = out_ul * 3.0 - (out_vl + out_wl + out_xl + out_yl) * 2.0;
                feedback_sum += f64::abs(self.feedback_er);
                self.feedback_bl = out_vl * 3.0 - (out_ul + out_wl + out_xl + out_yl) * 2.0;
                feedback_sum += f64::abs(self.feedback_bl);
                self.feedback_jr = out_fr * 3.0 - (out_ar + out_kr + out_pr + out_ur) * 2.0;
                feedback_sum += f64::abs(self.feedback_jr);
                self.feedback_cl = out_wl * 3.0 - (out_ul + out_vl + out_xl + out_yl) * 2.0;
                feedback_sum += f64::abs(self.feedback_cl);
                self.feedback_or = out_kr * 3.0 - (out_ar + out_fr + out_pr + out_ur) * 2.0;
                feedback_sum += f64::abs(self.feedback_or);
                self.feedback_dl = out_xl * 3.0 - (out_ul + out_vl + out_wl + out_yl) * 2.0;
                feedback_sum += f64::abs(self.feedback_dl);
                self.feedback_tr = out_pr * 3.0 - (out_ar + out_fr + out_kr + out_ur) * 2.0;
                feedback_sum += f64::abs(self.feedback_tr);
                self.feedback_el = out_yl * 3.0 - (out_ul + out_vl + out_wl + out_xl) * 2.0;
                feedback_sum += f64::abs(self.feedback_el);
                self.feedback_yr = out_ur * 3.0 - (out_ar + out_fr + out_kr + out_pr) * 2.0;
                feedback_sum += f64::abs(self.feedback_yr);
                input_sample_l = (out_ul + out_vl + out_wl + out_xl + out_yl) * 0.0008;
                input_sample_r = (out_ar + out_fr + out_kr + out_pr + out_ur) * 0.0008;
                input_sample_l += self.early_reflection_l * early_loudness;
                input_sample_r += self.early_reflection_r * early_loudness;
                self.bez[BEZ_CL] = self.bez[BEZ_BL];
                self.bez[BEZ_BL] = self.bez[BEZ_AL];
                self.bez[BEZ_AL] = input_sample_l;
                self.bez[BEZ_SAMP_L] = 0.0;
                self.bez[BEZ_CR] = self.bez[BEZ_BR];
                self.bez[BEZ_BR] = self.bez[BEZ_AR];
                self.bez[BEZ_AR] = input_sample_r;
                self.bez[BEZ_SAMP_R] = 0.0;
            }
            let cbl: f64 = self.bez[BEZ_CL] * (1.0 - self.bez[BEZ_CYCLE])
                + self.bez[BEZ_BL] * self.bez[BEZ_CYCLE];
            let cbr: f64 = self.bez[BEZ_CR] * (1.0 - self.bez[BEZ_CYCLE])
                + self.bez[BEZ_BR] * self.bez[BEZ_CYCLE];
            let bal: f64 = self.bez[BEZ_BL] * (1.0 - self.bez[BEZ_CYCLE])
                + self.bez[BEZ_AL] * self.bez[BEZ_CYCLE];
            let bar: f64 = self.bez[BEZ_BR] * (1.0 - self.bez[BEZ_CYCLE])
                + self.bez[BEZ_AR] * self.bez[BEZ_CYCLE];
            let cbal: f64 =
                (self.bez[BEZ_BL] + cbl * (1.0 - self.bez[BEZ_CYCLE]) + bal * self.bez[BEZ_CYCLE])
                    * 0.125;
            let cbar: f64 =
                (self.bez[BEZ_BR] + cbr * (1.0 - self.bez[BEZ_CYCLE]) + bar * self.bez[BEZ_CYCLE])
                    * 0.125;
            input_sample_l = cbal;
            input_sample_r = cbar;
            input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
            input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
