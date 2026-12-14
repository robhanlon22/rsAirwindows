//! kPlateB · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "kPlateB",
    "rskplb",
    &[
        Parameter::new("InputPad", 1.0),
        Parameter::new("Damping", 0.5).linear(0.0, 10.0),
        Parameter::new("Low Cut", 1.0).linear(0.0, 3.0),
        Parameter::new("Predelay", 0.0)
            .curve(|x| x.powi(2) * 0.5)
            .unit("sec"),
        Parameter::new("Wetness", 0.25),
    ],
);

const EARLY_A: i32 = 97;
const EARLY_B: i32 = 1123;
const EARLY_C: i32 = 379;
const EARLY_D: i32 = 619;
const EARLY_E: i32 = 1187;
const EARLY_F: i32 = 757;
const EARLY_G: i32 = 1151;
const EARLY_H: i32 = 13;
const EARLY_I: i32 = 1093;
const DELAY_A: i32 = 631;
const DELAY_B: i32 = 251;
const DELAY_C: i32 = 137;
const DELAY_D: i32 = 673;
const DELAY_E: i32 = 293;
const DELAY_F: i32 = 163;
const DELAY_G: i32 = 389;
const DELAY_H: i32 = 37;
const DELAY_I: i32 = 641;
const DELAY_J: i32 = 661;
const DELAY_K: i32 = 17;
const DELAY_L: i32 = 719;
const DELAY_M: i32 = 787;
const DELAY_N: i32 = 31;
const DELAY_O: i32 = 83;
const DELAY_P: i32 = 823;
const DELAY_Q: i32 = 127;
const DELAY_R: i32 = 653;
const DELAY_S: i32 = 3;
const DELAY_T: i32 = 613;
const DELAY_U: i32 = 857;
const DELAY_V: i32 = 431;
const DELAY_W: i32 = 53;
const DELAY_X: i32 = 607;
const DELAY_Y: i32 = 193;
#[derive(Debug)]
struct State {
    iir_al: f64,
    iir_bl: f64,
    gain_in: f64,
    gain_out_l: f64,
    gain_out_r: f64,
    e_al: [f64; 102],
    e_bl: Box<[f64]>,
    e_cl: Box<[f64]>,
    e_dl: Box<[f64]>,
    e_el: Box<[f64]>,
    e_fl: Box<[f64]>,
    e_gl: Box<[f64]>,
    e_hl: [f64; 18],
    e_il: Box<[f64]>,
    e_ar: [f64; 102],
    e_br: Box<[f64]>,
    e_cr: Box<[f64]>,
    e_dr: Box<[f64]>,
    e_er: Box<[f64]>,
    e_fr: Box<[f64]>,
    e_gr: Box<[f64]>,
    e_hr: [f64; 18],
    e_ir: Box<[f64]>,
    early_al: i32,
    early_ar: i32,
    early_bl: i32,
    early_br: i32,
    early_cl: i32,
    early_cr: i32,
    early_dl: i32,
    early_dr: i32,
    early_el: i32,
    early_er: i32,
    early_fl: i32,
    early_fr: i32,
    early_gl: i32,
    early_gr: i32,
    early_hl: i32,
    early_hr: i32,
    early_il: i32,
    early_ir: i32,
    a_al: Box<[f64]>,
    a_bl: Box<[f64]>,
    a_cl: Box<[f64]>,
    a_dl: Box<[f64]>,
    a_el: Box<[f64]>,
    a_fl: Box<[f64]>,
    a_gl: Box<[f64]>,
    a_hl: [f64; 42],
    a_il: Box<[f64]>,
    a_jl: Box<[f64]>,
    a_kl: [f64; 22],
    a_ll: Box<[f64]>,
    a_ml: Box<[f64]>,
    a_nl: [f64; 36],
    a_ol: [f64; 88],
    a_pl: Box<[f64]>,
    a_ql: Box<[f64]>,
    a_rl: Box<[f64]>,
    a_sl: [f64; 8],
    a_tl: Box<[f64]>,
    a_ul: Box<[f64]>,
    a_vl: Box<[f64]>,
    a_wl: [f64; 58],
    a_xl: Box<[f64]>,
    a_yl: Box<[f64]>,
    a_ar: Box<[f64]>,
    a_br: Box<[f64]>,
    a_cr: Box<[f64]>,
    a_dr: Box<[f64]>,
    a_er: Box<[f64]>,
    a_fr: Box<[f64]>,
    a_gr: Box<[f64]>,
    a_hr: [f64; 42],
    a_ir: Box<[f64]>,
    a_jr: Box<[f64]>,
    a_kr: [f64; 22],
    a_lr: Box<[f64]>,
    a_mr: Box<[f64]>,
    a_nr: [f64; 36],
    a_or: [f64; 88],
    a_pr: Box<[f64]>,
    a_qr: Box<[f64]>,
    a_rr: Box<[f64]>,
    a_sr: [f64; 8],
    a_tr: Box<[f64]>,
    a_ur: Box<[f64]>,
    a_vr: Box<[f64]>,
    a_wr: [f64; 58],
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
    last_ref_l: [f64; 7],
    iir_ar: f64,
    iir_br: f64,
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
    cycle: i32,
    fix_a: crate::biquad::Stereo,
    fix_b: crate::biquad::Stereo,
    fix_c: crate::biquad::Stereo,
    fix_d: crate::biquad::Stereo,
    prev_mulch_bl: f64,
    prev_mulch_br: f64,
    prev_mulch_cl: f64,
    prev_mulch_cr: f64,
    prev_mulch_dl: f64,
    prev_mulch_dr: f64,
    prev_mulch_el: f64,
    prev_mulch_er: f64,
    prev_out_al: f64,
    prev_out_ar: f64,
    prev_out_bl: f64,
    prev_out_br: f64,
    prev_out_cl: f64,
    prev_out_cr: f64,
    prev_in_cl: f64,
    prev_in_cr: f64,
    prev_in_dl: f64,
    prev_in_dr: f64,
    prev_in_el: f64,
    prev_in_er: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        Self {
            iir_al: 0.0,
            iir_bl: 0.0,
            gain_in: 1.0,
            gain_out_l: 1.0,
            gain_out_r: 1.0,
            e_al: [0.0; 102],
            e_bl: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_bl), 0.0, 1128),
            e_cl: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_cl), 0.0, 384),
            e_dl: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_dl), 0.0, 624),
            e_el: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_el), 0.0, 1192),
            e_fl: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_fl), 0.0, 762),
            e_gl: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_gl), 0.0, 1156),
            e_hl: [0.0; 18],
            e_il: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_il), 0.0, 1098),
            e_ar: [0.0; 102],
            e_br: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_br), 0.0, 1128),
            e_cr: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_cr), 0.0, 384),
            e_dr: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_dr), 0.0, 624),
            e_er: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_er), 0.0, 1192),
            e_fr: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_fr), 0.0, 762),
            e_gr: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_gr), 0.0, 1156),
            e_hr: [0.0; 18],
            e_ir: crate::buffer(old.as_deref_mut().map(|s| &mut s.e_ir), 0.0, 1098),
            early_al: 1,
            early_ar: 1,
            early_bl: 1,
            early_br: 1,
            early_cl: 1,
            early_cr: 1,
            early_dl: 1,
            early_dr: 1,
            early_el: 1,
            early_er: 1,
            early_fl: 1,
            early_fr: 1,
            early_gl: 1,
            early_gr: 1,
            early_hl: 1,
            early_hr: 1,
            early_il: 1,
            early_ir: 1,
            a_al: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_al), 0.0, 636),
            a_bl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_bl), 0.0, 256),
            a_cl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_cl), 0.0, 142),
            a_dl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_dl), 0.0, 678),
            a_el: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_el), 0.0, 298),
            a_fl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_fl), 0.0, 168),
            a_gl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_gl), 0.0, 394),
            a_hl: [0.0; 42],
            a_il: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_il), 0.0, 646),
            a_jl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_jl), 0.0, 666),
            a_kl: [0.0; 22],
            a_ll: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ll), 0.0, 724),
            a_ml: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ml), 0.0, 792),
            a_nl: [0.0; 36],
            a_ol: [0.0; 88],
            a_pl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_pl), 0.0, 828),
            a_ql: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ql), 0.0, 132),
            a_rl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_rl), 0.0, 658),
            a_sl: [0.0; 8],
            a_tl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_tl), 0.0, 618),
            a_ul: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ul), 0.0, 862),
            a_vl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_vl), 0.0, 436),
            a_wl: [0.0; 58],
            a_xl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_xl), 0.0, 612),
            a_yl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_yl), 0.0, 198),
            a_ar: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ar), 0.0, 636),
            a_br: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_br), 0.0, 256),
            a_cr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_cr), 0.0, 142),
            a_dr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_dr), 0.0, 678),
            a_er: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_er), 0.0, 298),
            a_fr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_fr), 0.0, 168),
            a_gr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_gr), 0.0, 394),
            a_hr: [0.0; 42],
            a_ir: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ir), 0.0, 646),
            a_jr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_jr), 0.0, 666),
            a_kr: [0.0; 22],
            a_lr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_lr), 0.0, 724),
            a_mr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_mr), 0.0, 792),
            a_nr: [0.0; 36],
            a_or: [0.0; 88],
            a_pr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_pr), 0.0, 828),
            a_qr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_qr), 0.0, 132),
            a_rr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_rr), 0.0, 658),
            a_sr: [0.0; 8],
            a_tr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_tr), 0.0, 618),
            a_ur: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ur), 0.0, 862),
            a_vr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_vr), 0.0, 436),
            a_wr: [0.0; 58],
            a_xr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_xr), 0.0, 612),
            a_yr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_yr), 0.0, 198),
            a_zl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_zl), 0.0, 24015),
            a_zr: crate::buffer(old.map(|s| &mut s.a_zr), 0.0, 24015),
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
            iir_ar: 0.0,
            iir_br: 0.0,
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
            cycle: 0,
            fix_a: Default::default(),
            fix_b: Default::default(),
            fix_c: Default::default(),
            fix_d: Default::default(),
            prev_mulch_bl: 0.0,
            prev_mulch_br: 0.0,
            prev_mulch_cl: 0.0,
            prev_mulch_cr: 0.0,
            prev_mulch_dl: 0.0,
            prev_mulch_dr: 0.0,
            prev_mulch_el: 0.0,
            prev_mulch_er: 0.0,
            prev_out_al: 0.0,
            prev_out_ar: 0.0,
            prev_out_bl: 0.0,
            prev_out_br: 0.0,
            prev_out_cl: 0.0,
            prev_out_cr: 0.0,
            prev_in_cl: 0.0,
            prev_in_cr: 0.0,
            prev_in_dl: 0.0,
            prev_in_dr: 0.0,
            prev_in_el: 0.0,
            prev_in_er: 0.0,
            noise: crate::noise::Stereo::default(),
        }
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
        let &[control_input_pad, control_damping, control_low_cut, control_predelay, control_wetness] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let mut cycle_end: i32 = f64::floor(overallscale) as i32;
        cycle_end = cycle_end.clamp(1, 4);
        if self.cycle > cycle_end - 1 {
            self.cycle = cycle_end - 1;
        }
        let down_rate: f64 = f64::from(sample_rate as f32 / cycle_end as f32);
        let input_pad = f64::from(control_input_pad);
        let mut regen = f64::from(control_damping) * 0.415 + 0.1;
        regen = regen * 0.0001 + 0.00024;
        let mut iir_amount = f64::from(control_low_cut) * 0.3 + 0.04;
        iir_amount = iir_amount * 1000.0 / down_rate;
        let early_volume = f64::powf(f64::from(control_predelay), 2.0) * 0.5;
        let adj_predelay: i32 = (down_rate * early_volume) as i32;
        let mut wet = f64::from(control_wetness) * 2.0;
        let mut dry: f64 = 2.0 - wet;
        wet = wet.clamp(0.0, 1.0);
        dry = dry.clamp(0.0, 1.0);
        self.fix_a.freq = 12.0 / down_rate;
        self.fix_a.reso = 0.0015625;
        self.fix_d.freq = 26.0 / down_rate;
        self.fix_d.reso = 0.0003025;
        self.fix_b.freq = (self.fix_a.freq + self.fix_a.freq + self.fix_d.freq) / 3.0;
        self.fix_b.reso = 0.0011425;
        self.fix_c.freq = (self.fix_a.freq + self.fix_d.freq + self.fix_d.freq) / 3.0;
        self.fix_c.reso = 0.0007225;
        let mut k = f64::tan(std::f64::consts::PI * self.fix_a.freq);
        let mut norm: f64 = 1.0 / (1.0 + k / self.fix_a.reso + k * k);
        self.fix_a.a0 = k / self.fix_a.reso * norm;
        self.fix_a.a1 = 0.0;
        self.fix_a.a2 = -self.fix_a.a0;
        self.fix_a.b1 = 2.0 * (k * k - 1.0) * norm;
        self.fix_a.b2 = (1.0 - k / self.fix_a.reso + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.fix_b.freq);
        norm = 1.0 / (1.0 + k / self.fix_b.reso + k * k);
        self.fix_b.a0 = k / self.fix_b.reso * norm;
        self.fix_b.a1 = 0.0;
        self.fix_b.a2 = -self.fix_b.a0;
        self.fix_b.b1 = 2.0 * (k * k - 1.0) * norm;
        self.fix_b.b2 = (1.0 - k / self.fix_b.reso + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.fix_c.freq);
        norm = 1.0 / (1.0 + k / self.fix_c.reso + k * k);
        self.fix_c.a0 = k / self.fix_c.reso * norm;
        self.fix_c.a1 = 0.0;
        self.fix_c.a2 = -self.fix_c.a0;
        self.fix_c.b1 = 2.0 * (k * k - 1.0) * norm;
        self.fix_c.b2 = (1.0 - k / self.fix_c.reso + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.fix_d.freq);
        norm = 1.0 / (1.0 + k / self.fix_d.reso + k * k);
        self.fix_d.a0 = k / self.fix_d.reso * norm;
        self.fix_d.a1 = 0.0;
        self.fix_d.a2 = -self.fix_d.a0;
        self.fix_d.b1 = 2.0 * (k * k - 1.0) * norm;
        self.fix_d.b2 = (1.0 - k / self.fix_d.reso + k * k) * norm;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut dry_sample_l: f64 = input_sample_l;
            let mut dry_sample_r: f64 = input_sample_r;
            self.cycle += 1;
            if self.cycle == cycle_end {
                if input_pad < 1.0 {
                    input_sample_l *= input_pad;
                    input_sample_r *= input_pad;
                }
                let mut out_sample: f64 = (input_sample_l + self.prev_in_cl) * 0.5;
                self.prev_in_cl = input_sample_l;
                input_sample_l = out_sample;
                out_sample = (input_sample_r + self.prev_in_cr) * 0.5;
                self.prev_in_cr = input_sample_r;
                input_sample_r = out_sample;
                out_sample = (input_sample_l + self.prev_in_dl) * 0.5;
                self.prev_in_dl = input_sample_l;
                input_sample_l = out_sample;
                out_sample = (input_sample_r + self.prev_in_dr) * 0.5;
                self.prev_in_dr = input_sample_r;
                input_sample_r = out_sample;
                self.iir_al = self.iir_al * (1.0 - iir_amount) + input_sample_l * iir_amount;
                input_sample_l -= self.iir_al;
                self.iir_ar = self.iir_ar * (1.0 - iir_amount) + input_sample_r * iir_amount;
                input_sample_r -= self.iir_ar;
                input_sample_l *= 0.25;
                input_sample_r *= 0.25;
                self.gain_in = self.gain_in.clamp(0.0078125, 1.0);
                input_sample_l *= self.gain_in;
                input_sample_r *= self.gain_in;
                self.gain_in += f64::sin(if f64::abs(input_sample_l * 4.0) > 1.0 {
                    4.0
                } else {
                    f64::abs(input_sample_l * 4.0)
                }) * f64::powf(input_sample_l, 4.0);
                self.gain_in += f64::sin(if f64::abs(input_sample_r * 4.0) > 1.0 {
                    4.0
                } else {
                    f64::abs(input_sample_r * 4.0)
                }) * f64::powf(input_sample_r, 4.0);
                input_sample_l *= 2.0;
                input_sample_r *= 2.0;
                input_sample_l = input_sample_l.clamp(-1.4137166941154, 1.4137166941154);
                if input_sample_l > 0.0 {
                    input_sample_l = input_sample_l / 2.0 * (2.8274333882308 - input_sample_l);
                } else {
                    input_sample_l = -(input_sample_l / -2.0) * (2.8274333882308 + input_sample_l);
                }
                input_sample_r = input_sample_r.clamp(-1.4137166941154, 1.4137166941154);
                if input_sample_r > 0.0 {
                    input_sample_r = input_sample_r / 2.0 * (2.8274333882308 - input_sample_r);
                } else {
                    input_sample_r = -(input_sample_r / -2.0) * (2.8274333882308 + input_sample_r);
                }
                self.iir_bl = self.iir_bl * (1.0 - iir_amount) + input_sample_l * iir_amount;
                input_sample_l -= self.iir_bl;
                self.iir_br = self.iir_br * (1.0 - iir_amount) + input_sample_r * iir_amount;
                input_sample_r -= self.iir_br;
                out_sample = (input_sample_l + self.prev_in_el) * 0.5;
                self.prev_in_el = input_sample_l;
                input_sample_l = out_sample;
                out_sample = (input_sample_r + self.prev_in_er) * 0.5;
                self.prev_in_er = input_sample_r;
                input_sample_r = out_sample;
                let mut oe_al: f64 = input_sample_l
                    - self.e_al[(self.early_al + 1
                        - (if self.early_al + 1 > EARLY_A {
                            EARLY_A + 1
                        } else {
                            0
                        })) as usize]
                        * 0.5;
                let mut oe_bl: f64 = input_sample_l
                    - self.e_bl[(self.early_bl + 1
                        - (if self.early_bl + 1 > EARLY_B {
                            EARLY_B + 1
                        } else {
                            0
                        })) as usize]
                        * 0.5;
                let mut oe_cl: f64 = input_sample_l
                    - self.e_cl[(self.early_cl + 1
                        - (if self.early_cl + 1 > EARLY_C {
                            EARLY_C + 1
                        } else {
                            0
                        })) as usize]
                        * 0.5;
                let mut oe_cr: f64 = input_sample_r
                    - self.e_cr[(self.early_cr + 1
                        - (if self.early_cr + 1 > EARLY_C {
                            EARLY_C + 1
                        } else {
                            0
                        })) as usize]
                        * 0.5;
                let mut oe_fr: f64 = input_sample_r
                    - self.e_fr[(self.early_fr + 1
                        - (if self.early_fr + 1 > EARLY_F {
                            EARLY_F + 1
                        } else {
                            0
                        })) as usize]
                        * 0.5;
                let mut oe_ir: f64 = input_sample_r
                    - self.e_ir[(self.early_ir + 1
                        - (if self.early_ir + 1 > EARLY_I {
                            EARLY_I + 1
                        } else {
                            0
                        })) as usize]
                        * 0.5;
                self.e_al[self.early_al as usize] = oe_al;
                oe_al *= 0.5;
                self.e_bl[self.early_bl as usize] = oe_bl;
                oe_bl *= 0.5;
                self.e_cl[self.early_cl as usize] = oe_cl;
                oe_cl *= 0.5;
                self.e_cr[self.early_cr as usize] = oe_cr;
                oe_cr *= 0.5;
                self.e_fr[self.early_fr as usize] = oe_fr;
                oe_fr *= 0.5;
                self.e_ir[self.early_ir as usize] = oe_ir;
                oe_ir *= 0.5;
                self.early_al += 1;
                if self.early_al < 0 || self.early_al > EARLY_A {
                    self.early_al = 0;
                }
                self.early_bl += 1;
                if self.early_bl < 0 || self.early_bl > EARLY_B {
                    self.early_bl = 0;
                }
                self.early_cl += 1;
                if self.early_cl < 0 || self.early_cl > EARLY_C {
                    self.early_cl = 0;
                }
                self.early_cr += 1;
                if self.early_cr < 0 || self.early_cr > EARLY_C {
                    self.early_cr = 0;
                }
                self.early_fr += 1;
                if self.early_fr < 0 || self.early_fr > EARLY_F {
                    self.early_fr = 0;
                }
                self.early_ir += 1;
                if self.early_ir < 0 || self.early_ir > EARLY_I {
                    self.early_ir = 0;
                }
                oe_al += self.e_al[(self.early_al
                    - (if self.early_al > EARLY_A {
                        EARLY_A + 1
                    } else {
                        0
                    })) as usize];
                oe_bl += self.e_bl[(self.early_bl
                    - (if self.early_bl > EARLY_B {
                        EARLY_B + 1
                    } else {
                        0
                    })) as usize];
                oe_cl += self.e_cl[(self.early_cl
                    - (if self.early_cl > EARLY_C {
                        EARLY_C + 1
                    } else {
                        0
                    })) as usize];
                oe_cr += self.e_cr[(self.early_cr
                    - (if self.early_cr > EARLY_C {
                        EARLY_C + 1
                    } else {
                        0
                    })) as usize];
                oe_fr += self.e_fr[(self.early_fr
                    - (if self.early_fr > EARLY_F {
                        EARLY_F + 1
                    } else {
                        0
                    })) as usize];
                oe_ir += self.e_ir[(self.early_ir
                    - (if self.early_ir > EARLY_I {
                        EARLY_I + 1
                    } else {
                        0
                    })) as usize];
                let mut oe_dl: f64 = oe_bl + oe_cl
                    - oe_al
                    - self.e_dl[(self.early_dl + 1
                        - (if self.early_dl + 1 > EARLY_D {
                            EARLY_D + 1
                        } else {
                            0
                        })) as usize]
                        * 0.5;
                let mut oe_el: f64 = oe_al + oe_cl
                    - oe_bl
                    - self.e_el[(self.early_el + 1
                        - (if self.early_el + 1 > EARLY_E {
                            EARLY_E + 1
                        } else {
                            0
                        })) as usize]
                        * 0.5;
                let mut oe_fl: f64 = oe_al + oe_bl
                    - oe_cl
                    - self.e_fl[(self.early_fl + 1
                        - (if self.early_fl + 1 > EARLY_F {
                            EARLY_F + 1
                        } else {
                            0
                        })) as usize]
                        * 0.5;
                let mut oe_br: f64 = oe_fr + oe_ir
                    - oe_cr
                    - self.e_br[(self.early_br + 1
                        - (if self.early_br + 1 > EARLY_B {
                            EARLY_B + 1
                        } else {
                            0
                        })) as usize]
                        * 0.5;
                let mut oe_er: f64 = oe_cr + oe_ir
                    - oe_fr
                    - self.e_er[(self.early_er + 1
                        - (if self.early_er + 1 > EARLY_E {
                            EARLY_E + 1
                        } else {
                            0
                        })) as usize]
                        * 0.5;
                let mut oe_hr: f64 = oe_cr + oe_fr
                    - oe_ir
                    - self.e_hr[(self.early_hr + 1
                        - (if self.early_hr + 1 > EARLY_H {
                            EARLY_H + 1
                        } else {
                            0
                        })) as usize]
                        * 0.5;
                self.e_dl[self.early_dl as usize] = oe_dl;
                oe_dl *= 0.5;
                self.e_el[self.early_el as usize] = oe_el;
                oe_el *= 0.5;
                self.e_fl[self.early_fl as usize] = oe_fl;
                oe_fl *= 0.5;
                self.e_br[self.early_br as usize] = oe_br;
                oe_br *= 0.5;
                self.e_er[self.early_er as usize] = oe_er;
                oe_er *= 0.5;
                self.e_hr[self.early_hr as usize] = oe_hr;
                oe_hr *= 0.5;
                self.early_dl += 1;
                if self.early_dl < 0 || self.early_dl > EARLY_D {
                    self.early_dl = 0;
                }
                self.early_el += 1;
                if self.early_el < 0 || self.early_el > EARLY_E {
                    self.early_el = 0;
                }
                self.early_fl += 1;
                if self.early_fl < 0 || self.early_fl > EARLY_F {
                    self.early_fl = 0;
                }
                self.early_br += 1;
                if self.early_br < 0 || self.early_br > EARLY_B {
                    self.early_br = 0;
                }
                self.early_er += 1;
                if self.early_er < 0 || self.early_er > EARLY_E {
                    self.early_er = 0;
                }
                self.early_hr += 1;
                if self.early_hr < 0 || self.early_hr > EARLY_H {
                    self.early_hr = 0;
                }
                oe_dl += self.e_dl[(self.early_dl
                    - (if self.early_dl > EARLY_D {
                        EARLY_D + 1
                    } else {
                        0
                    })) as usize];
                oe_el += self.e_el[(self.early_el
                    - (if self.early_el > EARLY_E {
                        EARLY_E + 1
                    } else {
                        0
                    })) as usize];
                oe_fl += self.e_fl[(self.early_fl
                    - (if self.early_fl > EARLY_F {
                        EARLY_F + 1
                    } else {
                        0
                    })) as usize];
                oe_br += self.e_br[(self.early_br
                    - (if self.early_br > EARLY_B {
                        EARLY_B + 1
                    } else {
                        0
                    })) as usize];
                oe_er += self.e_er[(self.early_er
                    - (if self.early_er > EARLY_E {
                        EARLY_E + 1
                    } else {
                        0
                    })) as usize];
                oe_hr += self.e_hr[(self.early_hr
                    - (if self.early_hr > EARLY_H {
                        EARLY_H + 1
                    } else {
                        0
                    })) as usize];
                let mut oe_gl: f64 = oe_el + oe_fl
                    - oe_dl
                    - self.e_gl[(self.early_gl + 1
                        - (if self.early_gl + 1 > EARLY_G {
                            EARLY_G + 1
                        } else {
                            0
                        })) as usize]
                        * 0.5;
                let mut oe_hl: f64 = oe_dl + oe_fl
                    - oe_el
                    - self.e_hl[(self.early_hl + 1
                        - (if self.early_hl + 1 > EARLY_H {
                            EARLY_H + 1
                        } else {
                            0
                        })) as usize]
                        * 0.5;
                let mut oe_il: f64 = oe_dl + oe_el
                    - oe_fl
                    - self.e_il[(self.early_il + 1
                        - (if self.early_il + 1 > EARLY_I {
                            EARLY_I + 1
                        } else {
                            0
                        })) as usize]
                        * 0.5;
                let mut oe_ar: f64 = oe_er + oe_hr
                    - oe_br
                    - self.e_ar[(self.early_ar + 1
                        - (if self.early_ar + 1 > EARLY_A {
                            EARLY_A + 1
                        } else {
                            0
                        })) as usize]
                        * 0.5;
                let mut oe_dr: f64 = oe_br + oe_hr
                    - oe_er
                    - self.e_dr[(self.early_dr + 1
                        - (if self.early_dr + 1 > EARLY_D {
                            EARLY_D + 1
                        } else {
                            0
                        })) as usize]
                        * 0.5;
                let mut oe_gr: f64 = oe_br + oe_er
                    - oe_hr
                    - self.e_gr[(self.early_gr + 1
                        - (if self.early_gr + 1 > EARLY_G {
                            EARLY_G + 1
                        } else {
                            0
                        })) as usize]
                        * 0.5;
                self.e_gl[self.early_gl as usize] = oe_gl;
                oe_gl *= 0.5;
                self.e_hl[self.early_hl as usize] = oe_hl;
                oe_hl *= 0.5;
                self.e_il[self.early_il as usize] = oe_il;
                oe_il *= 0.5;
                self.e_ar[self.early_ar as usize] = oe_ar;
                oe_ar *= 0.5;
                self.e_dr[self.early_dr as usize] = oe_dr;
                oe_dr *= 0.5;
                self.e_gr[self.early_gr as usize] = oe_gr;
                oe_gr *= 0.5;
                self.early_gl += 1;
                if self.early_gl < 0 || self.early_gl > EARLY_G {
                    self.early_gl = 0;
                }
                self.early_hl += 1;
                if self.early_hl < 0 || self.early_hl > EARLY_H {
                    self.early_hl = 0;
                }
                self.early_il += 1;
                if self.early_il < 0 || self.early_il > EARLY_I {
                    self.early_il = 0;
                }
                self.early_ar += 1;
                if self.early_ar < 0 || self.early_ar > EARLY_A {
                    self.early_ar = 0;
                }
                self.early_dr += 1;
                if self.early_dr < 0 || self.early_dr > EARLY_D {
                    self.early_dr = 0;
                }
                self.early_gr += 1;
                if self.early_gr < 0 || self.early_gr > EARLY_G {
                    self.early_gr = 0;
                }
                oe_gl += self.e_gl[(self.early_gl
                    - (if self.early_gl > EARLY_G {
                        EARLY_G + 1
                    } else {
                        0
                    })) as usize];
                oe_hl += self.e_hl[(self.early_hl
                    - (if self.early_hl > EARLY_H {
                        EARLY_H + 1
                    } else {
                        0
                    })) as usize];
                oe_il += self.e_il[(self.early_il
                    - (if self.early_il > EARLY_I {
                        EARLY_I + 1
                    } else {
                        0
                    })) as usize];
                oe_ar += self.e_ar[(self.early_ar
                    - (if self.early_ar > EARLY_A {
                        EARLY_A + 1
                    } else {
                        0
                    })) as usize];
                oe_dr += self.e_dr[(self.early_dr
                    - (if self.early_dr > EARLY_D {
                        EARLY_D + 1
                    } else {
                        0
                    })) as usize];
                oe_gr += self.e_gr[(self.early_gr
                    - (if self.early_gr > EARLY_G {
                        EARLY_G + 1
                    } else {
                        0
                    })) as usize];
                self.a_zl[self.count_z as usize] = (oe_gl + oe_hl + oe_il) * 0.25;
                self.a_zr[self.count_z as usize] = (oe_ar + oe_dr + oe_gr) * 0.25;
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
                self.a_al[self.count_al as usize] = input_sample_l + self.feedback_al * regen;
                self.a_bl[self.count_bl as usize] = input_sample_l + self.feedback_bl * regen;
                self.a_cl[self.count_cl as usize] = input_sample_l + self.feedback_cl * regen;
                self.a_dl[self.count_dl as usize] = input_sample_l + self.feedback_dl * regen;
                self.a_el[self.count_el as usize] = input_sample_l + self.feedback_el * regen;
                self.a_er[self.count_er as usize] = input_sample_r + self.feedback_er * regen;
                self.a_jr[self.count_jr as usize] = input_sample_r + self.feedback_jr * regen;
                self.a_or[self.count_or as usize] = input_sample_r + self.feedback_or * regen;
                self.a_tr[self.count_tr as usize] = input_sample_r + self.feedback_tr * regen;
                self.a_yr[self.count_yr as usize] = input_sample_r + self.feedback_yr * regen;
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
                let mut out_al: f64 = self.a_al[(self.count_al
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
                let mut out_er: f64 = self.a_er[(self.count_er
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
                out_sample = self.fix_a.left(out_al);
                out_al = out_sample;
                out_sample = self.fix_a.right(out_er);
                out_er = out_sample;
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
                let mut out_fl: f64 = self.a_fl[(self.count_fl
                    - (if self.count_fl > DELAY_F {
                        DELAY_F + 1
                    } else {
                        0
                    })) as usize];
                let mut out_gl: f64 = self.a_gl[(self.count_gl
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
                let mut out_dr: f64 = self.a_dr[(self.count_dr
                    - (if self.count_dr > DELAY_D {
                        DELAY_D + 1
                    } else {
                        0
                    })) as usize];
                let mut out_ir: f64 = self.a_ir[(self.count_ir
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
                out_sample = self.fix_b.left(out_fl);
                out_fl = out_sample;
                out_sample = self.fix_b.right(out_dr);
                out_dr = out_sample;
                out_sample = (out_gl + self.prev_mulch_bl) * 0.5;
                self.prev_mulch_bl = out_gl;
                out_gl = out_sample;
                out_sample = (out_ir + self.prev_mulch_br) * 0.5;
                self.prev_mulch_br = out_ir;
                out_ir = out_sample;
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
                let mut out_kl: f64 = self.a_kl[(self.count_kl
                    - (if self.count_kl > DELAY_K {
                        DELAY_K + 1
                    } else {
                        0
                    })) as usize];
                let mut out_ll: f64 = self.a_ll[(self.count_ll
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
                let mut out_cr: f64 = self.a_cr[(self.count_cr
                    - (if self.count_cr > DELAY_C {
                        DELAY_C + 1
                    } else {
                        0
                    })) as usize];
                let mut out_hr: f64 = self.a_hr[(self.count_hr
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
                out_sample = self.fix_c.left(out_kl);
                out_kl = out_sample;
                out_sample = self.fix_c.right(out_cr);
                out_cr = out_sample;
                out_sample = (out_ll + self.prev_mulch_cl) * 0.5;
                self.prev_mulch_cl = out_ll;
                out_ll = out_sample;
                out_sample = (out_hr + self.prev_mulch_cr) * 0.5;
                self.prev_mulch_cr = out_hr;
                out_hr = out_sample;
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
                let mut out_pl: f64 = self.a_pl[(self.count_pl
                    - (if self.count_pl > DELAY_P {
                        DELAY_P + 1
                    } else {
                        0
                    })) as usize];
                let mut out_ql: f64 = self.a_ql[(self.count_ql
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
                let mut out_br: f64 = self.a_br[(self.count_br
                    - (if self.count_br > DELAY_B {
                        DELAY_B + 1
                    } else {
                        0
                    })) as usize];
                let mut out_gr: f64 = self.a_gr[(self.count_gr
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
                out_sample = self.fix_d.left(out_pl);
                out_pl = out_sample;
                out_sample = self.fix_d.right(out_br);
                out_br = out_sample;
                out_sample = (out_ql + self.prev_mulch_dl) * 0.5;
                self.prev_mulch_dl = out_ql;
                out_ql = out_sample;
                out_sample = (out_gr + self.prev_mulch_dr) * 0.5;
                self.prev_mulch_dr = out_gr;
                out_gr = out_sample;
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
                let out_ul: f64 = self.a_ul[(self.count_ul
                    - (if self.count_ul > DELAY_U {
                        DELAY_U + 1
                    } else {
                        0
                    })) as usize];
                let mut out_vl: f64 = self.a_vl[(self.count_vl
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
                let mut out_fr: f64 = self.a_fr[(self.count_fr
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
                out_sample = (out_vl + self.prev_mulch_el) * 0.5;
                self.prev_mulch_el = out_vl;
                out_vl = out_sample;
                out_sample = (out_fr + self.prev_mulch_er) * 0.5;
                self.prev_mulch_er = out_fr;
                out_fr = out_sample;
                self.feedback_er = out_ul * 3.0 - (out_vl + out_wl + out_xl + out_yl) * 2.0;
                self.feedback_al = out_ar * 3.0 - (out_fr + out_kr + out_pr + out_ur) * 2.0;
                self.feedback_jr = out_vl * 3.0 - (out_ul + out_wl + out_xl + out_yl) * 2.0;
                self.feedback_bl = out_fr * 3.0 - (out_ar + out_kr + out_pr + out_ur) * 2.0;
                self.feedback_or = out_wl * 3.0 - (out_ul + out_vl + out_xl + out_yl) * 2.0;
                self.feedback_cl = out_kr * 3.0 - (out_ar + out_fr + out_pr + out_ur) * 2.0;
                self.feedback_dl = out_xl * 3.0 - (out_ul + out_vl + out_wl + out_yl) * 2.0;
                self.feedback_tr = out_pr * 3.0 - (out_ar + out_fr + out_kr + out_ur) * 2.0;
                self.feedback_el = out_yl * 3.0 - (out_ul + out_vl + out_wl + out_xl) * 2.0;
                self.feedback_yr = out_ur * 3.0 - (out_ar + out_fr + out_kr + out_pr) * 2.0;
                input_sample_l = (out_ul + out_vl + out_wl + out_xl + out_yl) * 0.0016;
                input_sample_r = (out_ar + out_fr + out_kr + out_pr + out_ur) * 0.0016;
                input_sample_l *= 0.5;
                input_sample_r *= 0.5;
                self.gain_out_l = self.gain_out_l.clamp(0.0078125, 1.0);
                self.gain_out_r = self.gain_out_r.clamp(0.0078125, 1.0);
                input_sample_l *= self.gain_out_l;
                input_sample_r *= self.gain_out_r;
                self.gain_out_l += f64::sin(if f64::abs(input_sample_l * 4.0) > 1.0 {
                    4.0
                } else {
                    f64::abs(input_sample_l * 4.0)
                }) * f64::powf(input_sample_l, 4.0);
                self.gain_out_r += f64::sin(if f64::abs(input_sample_r * 4.0) > 1.0 {
                    4.0
                } else {
                    f64::abs(input_sample_r * 4.0)
                }) * f64::powf(input_sample_r, 4.0);
                input_sample_l *= 2.0;
                input_sample_r *= 2.0;
                out_sample = (input_sample_l + self.prev_out_al) * 0.5;
                self.prev_out_al = input_sample_l;
                input_sample_l = out_sample;
                out_sample = (input_sample_r + self.prev_out_ar) * 0.5;
                self.prev_out_ar = input_sample_r;
                input_sample_r = out_sample;
                out_sample = (input_sample_l + self.prev_out_bl) * 0.5;
                self.prev_out_bl = input_sample_l;
                input_sample_l = out_sample;
                out_sample = (input_sample_r + self.prev_out_br) * 0.5;
                self.prev_out_br = input_sample_r;
                input_sample_r = out_sample;
                out_sample = (input_sample_l + self.prev_out_cl) * 0.5;
                self.prev_out_cl = input_sample_l;
                input_sample_l = out_sample;
                out_sample = (input_sample_r + self.prev_out_cr) * 0.5;
                self.prev_out_cr = input_sample_r;
                input_sample_r = out_sample;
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
            input_sample_l = input_sample_l.clamp(-2.8, 2.8);
            input_sample_r = input_sample_r.clamp(-2.8, 2.8);
            if input_sample_l > 0.0 {
                input_sample_l = input_sample_l * 2.0 / (2.8274333882308 - input_sample_l);
            } else {
                input_sample_l = -(input_sample_l * -2.0) / (2.8274333882308 + input_sample_l);
            }
            if input_sample_r > 0.0 {
                input_sample_r = input_sample_r * 2.0 / (2.8274333882308 - input_sample_r);
            } else {
                input_sample_r = -(input_sample_r * -2.0) / (2.8274333882308 + input_sample_r);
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
