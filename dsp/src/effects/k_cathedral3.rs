//! kCathedral3 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "kCathedral3",
    "rskctj",
    &[
        Parameter::new("Top dB", 0.5).linear(70.0, 140.0).unit("dB"),
        Parameter::new("Regen", 0.5),
        Parameter::new("DeRez", 1.0),
        Parameter::new("Predlay", 0.0),
        Parameter::new("Wetness", 0.25),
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
const DSC_BUF: i32 = 90;
const PREDELAY: i32 = 15000;
const VLFPREDELAY: i32 = 11000;
const DELAY_A: i32 = 824;
const DELAY_B: i32 = 982;
const DELAY_C: i32 = 753;
const DELAY_D: i32 = 402;
const DELAY_E: i32 = 1206;
const DELAY_F: i32 = 1235;
const DELAY_G: i32 = 1396;
const DELAY_H: i32 = 1330;
const DELAY_I: i32 = 248;
const DELAY_J: i32 = 62;
const DELAY_K: i32 = 1407;
const DELAY_L: i32 = 40;
const DELAY_M: i32 = 245;
const DELAY_N: i32 = 1088;
const DELAY_O: i32 = 775;
const DELAY_P: i32 = 13;
const DELAY_Q: i32 = 1299;
const DELAY_R: i32 = 127;
const DELAY_S: i32 = 1497;
const DELAY_T: i32 = 386;
const DELAY_U: i32 = 11;
const DELAY_V: i32 = 971;
const DELAY_W: i32 = 1403;
const DELAY_X: i32 = 81;
const DELAY_Y: i32 = 1480;
/// Three nonlinear low-frequency stages on each side of the delay network.
#[derive(Debug, Default)]
struct BassFilter {
    history: [f64; 3],
}

impl BassFilter {
    fn process(&mut self, mut sample: f64) -> f64 {
        for state in &mut self.history {
            sample = crate::math::bass_stage(state, sample);
        }
        (-sample).clamp(-0.25, 0.25)
    }
}

#[derive(Debug)]
struct State {
    gain_out_l: f64,
    gain_out_r: f64,
    a_al: Box<[f64]>,
    a_bl: Box<[f64]>,
    a_cl: Box<[f64]>,
    a_dl: Box<[f64]>,
    a_el: Box<[f64]>,
    a_fl: Box<[f64]>,
    a_gl: Box<[f64]>,
    a_hl: Box<[f64]>,
    a_il: Box<[f64]>,
    a_jl: [f64; 67],
    a_kl: Box<[f64]>,
    a_ll: [f64; 45],
    a_ml: Box<[f64]>,
    a_nl: Box<[f64]>,
    a_ol: Box<[f64]>,
    a_pl: [f64; 18],
    a_ql: Box<[f64]>,
    a_rl: Box<[f64]>,
    a_sl: Box<[f64]>,
    a_tl: Box<[f64]>,
    a_ul: [f64; 16],
    a_vl: Box<[f64]>,
    a_wl: Box<[f64]>,
    a_xl: [f64; 86],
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
    a_jr: [f64; 67],
    a_kr: Box<[f64]>,
    a_lr: [f64; 45],
    a_mr: Box<[f64]>,
    a_nr: Box<[f64]>,
    a_or: Box<[f64]>,
    a_pr: [f64; 18],
    a_qr: Box<[f64]>,
    a_rr: Box<[f64]>,
    a_sr: Box<[f64]>,
    a_tr: Box<[f64]>,
    a_ur: [f64; 16],
    a_vr: Box<[f64]>,
    a_wr: Box<[f64]>,
    a_xr: [f64; 86],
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
    bass_in_l: BassFilter,
    bass_in_r: BassFilter,
    bass_out_l: BassFilter,
    bass_out_r: BassFilter,
    d_ba_l: [f64; 95],
    d_ba_pos_l: f64,
    d_ba_xl: i32,
    d_ba_r: [f64; 95],
    d_ba_pos_r: f64,
    d_ba_xr: i32,
    d_bb_l: [f64; 95],
    d_bb_pos_l: f64,
    d_bb_xl: i32,
    d_bb_r: [f64; 95],
    d_bb_pos_r: f64,
    d_bb_xr: i32,
    d_bc_l: [f64; 95],
    d_bc_pos_l: f64,
    d_bc_xl: i32,
    d_bc_r: [f64; 95],
    d_bc_pos_r: f64,
    d_bc_xr: i32,
    d_bd_l: [f64; 95],
    d_bd_pos_l: f64,
    d_bd_xl: i32,
    d_bd_r: [f64; 95],
    d_bd_pos_r: f64,
    d_bd_xr: i32,
    d_be_l: [f64; 95],
    d_be_pos_l: f64,
    d_be_xl: i32,
    d_be_r: [f64; 95],
    d_be_pos_r: f64,
    d_be_xr: i32,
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
            gain_out_l: 0.0,
            gain_out_r: 1.0,
            a_al: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_al), 0.0, 829),
            a_bl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_bl), 0.0, 987),
            a_cl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_cl), 0.0, 758),
            a_dl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_dl), 0.0, 407),
            a_el: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_el), 0.0, 1211),
            a_fl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_fl), 0.0, 1240),
            a_gl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_gl), 0.0, 1401),
            a_hl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_hl), 0.0, 1335),
            a_il: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_il), 0.0, 253),
            a_jl: [0.0; 67],
            a_kl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_kl), 0.0, 1412),
            a_ll: [0.0; 45],
            a_ml: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ml), 0.0, 250),
            a_nl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_nl), 0.0, 1093),
            a_ol: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ol), 0.0, 780),
            a_pl: [0.0; 18],
            a_ql: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ql), 0.0, 1304),
            a_rl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_rl), 0.0, 132),
            a_sl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_sl), 0.0, 1502),
            a_tl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_tl), 0.0, 391),
            a_ul: [0.0; 16],
            a_vl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_vl), 0.0, 976),
            a_wl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_wl), 0.0, 1408),
            a_xl: [0.0; 86],
            a_yl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_yl), 0.0, 1485),
            a_ar: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ar), 0.0, 829),
            a_br: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_br), 0.0, 987),
            a_cr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_cr), 0.0, 758),
            a_dr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_dr), 0.0, 407),
            a_er: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_er), 0.0, 1211),
            a_fr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_fr), 0.0, 1240),
            a_gr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_gr), 0.0, 1401),
            a_hr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_hr), 0.0, 1335),
            a_ir: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ir), 0.0, 253),
            a_jr: [0.0; 67],
            a_kr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_kr), 0.0, 1412),
            a_lr: [0.0; 45],
            a_mr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_mr), 0.0, 250),
            a_nr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_nr), 0.0, 1093),
            a_or: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_or), 0.0, 780),
            a_pr: [0.0; 18],
            a_qr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_qr), 0.0, 1304),
            a_rr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_rr), 0.0, 132),
            a_sr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_sr), 0.0, 1502),
            a_tr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_tr), 0.0, 391),
            a_ur: [0.0; 16],
            a_vr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_vr), 0.0, 976),
            a_wr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_wr), 0.0, 1408),
            a_xr: [0.0; 86],
            a_yr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_yr), 0.0, 1485),
            a_zl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_zl), 0.0, 15005),
            a_zr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_zr), 0.0, 15005),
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
            bass_in_l: BassFilter::default(),
            bass_in_r: BassFilter::default(),
            bass_out_l: BassFilter::default(),
            bass_out_r: BassFilter::default(),
            d_ba_l: [0.0; 95],
            d_ba_pos_l: 0.0,
            d_ba_xl: 1,
            d_ba_r: [0.0; 95],
            d_ba_pos_r: 0.0,
            d_ba_xr: 1,
            d_bb_l: [0.0; 95],
            d_bb_pos_l: 0.0,
            d_bb_xl: 1,
            d_bb_r: [0.0; 95],
            d_bb_pos_r: 0.0,
            d_bb_xr: 1,
            d_bc_l: [0.0; 95],
            d_bc_pos_l: 0.0,
            d_bc_xl: 1,
            d_bc_r: [0.0; 95],
            d_bc_pos_r: 0.0,
            d_bc_xr: 1,
            d_bd_l: [0.0; 95],
            d_bd_pos_l: 0.0,
            d_bd_xl: 1,
            d_bd_r: [0.0; 95],
            d_bd_pos_r: 0.0,
            d_bd_xr: 1,
            d_be_l: [0.0; 95],
            d_be_pos_l: 0.0,
            d_be_xl: 1,
            d_be_r: [0.0; 95],
            d_be_pos_r: 0.0,
            d_be_xr: 1,
            bez: [0.0; 13],
            noise: crate::noise::Stereo::default(),
        };
        state.gain_out_l = state.gain_out_r;
        state.vib_br = 0.0;
        state.vib_bl = 0.0;
        state.vib_ar = 0.0;
        state.vib_al = state.vib_ar;
        state.vibrato_l = state.vib_al;
        state.bez[BEZ_CYCLE] = 1.0;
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
        let &[control_top_d_b, control_regen, control_de_rez, control_predlay, control_wetness] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let refd_b = f64::from(control_top_d_b) * 70.0 + 70.0;
        let topd_b: f64 = 7.5e-08 * f64::powf(10.0, refd_b / 20.0) * overallscale * 2.5e-05;
        let regen: f64 = (1.0 - f64::powf(1.0 - f64::from(control_regen), 3.0)) * 0.00029;
        let mut derez = f64::from(control_de_rez) / overallscale;
        derez = derez.clamp(0.0005, 1.0);
        derez = 1.0 / f64::from((1.0 / derez) as i32);
        let pear_stages: i32 = 5;
        let mut pear: f64 = 0.2 / derez;
        if pear > 1.0 {
            pear = 1.0;
        }
        let pear_scaled: f64 = 0.15 / overallscale;
        let adj_predelay: i32 = (f64::from(PREDELAY as f32 * control_predlay) * derez) as i32;
        let adj_sub_delay: i32 = (f64::from(VLFPREDELAY) * derez) as i32;
        let mut wet = f64::from(control_wetness) * 2.0;
        let mut dry: f64 = 2.0 - wet;
        if wet > 1.0 {
            wet = 1.0;
        } else {
            wet *= wet;
        }
        if wet < 0.0 {
            wet = 0.0;
        }
        dry = dry.clamp(0.0, 1.0);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut dry_sample_l: f64 = input_sample_l;
            let mut dry_sample_r: f64 = input_sample_r;
            self.bez[BEZ_CYCLE] += derez;
            self.bez[BEZ_SAMP_L] += (input_sample_l + self.bez[BEZ_IN_L]) * derez;
            self.bez[BEZ_SAMP_R] += (input_sample_r + self.bez[BEZ_IN_R]) * derez;
            self.bez[BEZ_IN_L] = input_sample_l;
            self.bez[BEZ_IN_R] = input_sample_r;
            if self.bez[BEZ_CYCLE] > 1.0 {
                self.bez[BEZ_CYCLE] = 0.0;
                self.a_zl[self.count_z as usize] = self.bez[BEZ_SAMP_L];
                self.a_zr[self.count_z as usize] = self.bez[BEZ_SAMP_R];
                self.count_z += 1;
                if self.count_z < 0 || self.count_z > adj_predelay {
                    self.count_z = 0;
                }
                let mut avg_samp_l: f64 = self.a_zl[(self.count_z
                    - (if self.count_z > adj_predelay {
                        adj_predelay + 1
                    } else {
                        0
                    })) as usize];
                let mut avg_samp_r: f64 = self.a_zr[(self.count_z
                    - (if self.count_z > adj_predelay {
                        adj_predelay + 1
                    } else {
                        0
                    })) as usize];
                let mut out_sample_l = self.bass_in_l.process(avg_samp_l * 0.00187) * 16.0;
                let mut out_sample_r = self.bass_in_r.process(avg_samp_r * 0.00187) * 16.0;
                avg_samp_l -= out_sample_l;
                avg_samp_r -= out_sample_r;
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
                avg_samp_l += out_sample_l;
                avg_samp_r += out_sample_r;
                self.a_al[self.count_al as usize] = avg_samp_l + self.feedback_al * regen;
                self.a_bl[self.count_bl as usize] = avg_samp_l + self.feedback_bl * regen;
                self.a_cl[self.count_cl as usize] = avg_samp_l + self.feedback_cl * regen;
                self.a_dl[self.count_dl as usize] = avg_samp_l + self.feedback_dl * regen;
                self.a_el[self.count_el as usize] = avg_samp_l + self.feedback_el * regen;
                self.a_er[self.count_er as usize] = avg_samp_r + self.feedback_er * regen;
                self.a_jr[self.count_jr as usize] = avg_samp_r + self.feedback_jr * regen;
                self.a_or[self.count_or as usize] = avg_samp_r + self.feedback_or * regen;
                self.a_tr[self.count_tr as usize] = avg_samp_r + self.feedback_tr * regen;
                self.a_yr[self.count_yr as usize] = avg_samp_r + self.feedback_yr * regen;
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
                self.feedback_al = out_ar * 3.0 - (out_fr + out_kr + out_pr + out_ur) * 2.0;
                self.feedback_er = out_ul * 3.0 - (out_vl + out_wl + out_xl + out_yl) * 2.0;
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
                self.feedback_al *= topd_b;
                self.feedback_al = self.feedback_al.clamp(-0.222, 0.222);
                self.d_ba_l[self.d_ba_xl as usize] = self.feedback_al;
                self.d_ba_pos_l *= 0.5;
                self.d_ba_pos_l +=
                    f64::abs(self.feedback_al * (self.feedback_al * 0.25 - 0.5) * 0.5);
                let mut d_bdly: i32 = f64::floor(self.d_ba_pos_l * f64::from(DSC_BUF)) as i32;
                let mut d_bi: f64 = self.d_ba_pos_l * f64::from(DSC_BUF) - f64::from(d_bdly);
                self.feedback_al = self.d_ba_l
                    [(self.d_ba_xl - d_bdly).rem_euclid(DSC_BUF) as usize]
                    * (1.0 - d_bi);
                d_bdly += 1;
                self.feedback_al +=
                    self.d_ba_l[(self.d_ba_xl - d_bdly).rem_euclid(DSC_BUF) as usize] * d_bi;
                self.d_ba_xl += 1;
                if self.d_ba_xl < 0 || self.d_ba_xl >= DSC_BUF {
                    self.d_ba_xl = 0;
                }
                self.feedback_al /= topd_b;
                self.feedback_er *= topd_b;
                self.feedback_er = self.feedback_er.clamp(-0.222, 0.222);
                self.d_ba_r[self.d_ba_xr as usize] = self.feedback_er;
                self.d_ba_pos_r *= 0.5;
                self.d_ba_pos_r +=
                    f64::abs(self.feedback_er * (self.feedback_er * 0.25 - 0.5) * 0.5);
                d_bdly = f64::floor(self.d_ba_pos_r * f64::from(DSC_BUF)) as i32;
                d_bi = self.d_ba_pos_r * f64::from(DSC_BUF) - f64::from(d_bdly);
                self.feedback_er = self.d_ba_r
                    [(self.d_ba_xr - d_bdly).rem_euclid(DSC_BUF) as usize]
                    * (1.0 - d_bi);
                d_bdly += 1;
                self.feedback_er +=
                    self.d_ba_r[(self.d_ba_xr - d_bdly).rem_euclid(DSC_BUF) as usize] * d_bi;
                self.d_ba_xr += 1;
                if self.d_ba_xr < 0 || self.d_ba_xr >= DSC_BUF {
                    self.d_ba_xr = 0;
                }
                self.feedback_er /= topd_b;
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
                self.feedback_bl *= topd_b;
                self.feedback_bl = self.feedback_bl.clamp(-0.222, 0.222);
                self.d_bb_l[self.d_bb_xl as usize] = self.feedback_bl;
                self.d_bb_pos_l *= 0.5;
                self.d_bb_pos_l +=
                    f64::abs(self.feedback_bl * (self.feedback_bl * 0.25 - 0.5) * 0.5);
                d_bdly = f64::floor(self.d_bb_pos_l * f64::from(DSC_BUF)) as i32;
                d_bi = self.d_bb_pos_l * f64::from(DSC_BUF) - f64::from(d_bdly);
                self.feedback_bl = self.d_bb_l
                    [(self.d_bb_xl - d_bdly).rem_euclid(DSC_BUF) as usize]
                    * (1.0 - d_bi);
                d_bdly += 1;
                self.feedback_bl +=
                    self.d_bb_l[(self.d_bb_xl - d_bdly).rem_euclid(DSC_BUF) as usize] * d_bi;
                self.d_bb_xl += 1;
                if self.d_bb_xl < 0 || self.d_bb_xl >= DSC_BUF {
                    self.d_bb_xl = 0;
                }
                self.feedback_bl /= topd_b;
                self.feedback_jr *= topd_b;
                self.feedback_jr = self.feedback_jr.clamp(-0.222, 0.222);
                self.d_bb_r[self.d_bb_xr as usize] = self.feedback_jr;
                self.d_bb_pos_r *= 0.5;
                self.d_bb_pos_r +=
                    f64::abs(self.feedback_jr * (self.feedback_jr * 0.25 - 0.5) * 0.5);
                d_bdly = f64::floor(self.d_bb_pos_r * f64::from(DSC_BUF)) as i32;
                d_bi = self.d_bb_pos_r * f64::from(DSC_BUF) - f64::from(d_bdly);
                self.feedback_jr = self.d_bb_r
                    [(self.d_bb_xr - d_bdly).rem_euclid(DSC_BUF) as usize]
                    * (1.0 - d_bi);
                d_bdly += 1;
                self.feedback_jr +=
                    self.d_bb_r[(self.d_bb_xr - d_bdly).rem_euclid(DSC_BUF) as usize] * d_bi;
                self.d_bb_xr += 1;
                if self.d_bb_xr < 0 || self.d_bb_xr >= DSC_BUF {
                    self.d_bb_xr = 0;
                }
                self.feedback_jr /= topd_b;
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
                self.feedback_cl *= topd_b;
                self.feedback_cl = self.feedback_cl.clamp(-0.222, 0.222);
                self.d_bc_l[self.d_bc_xl as usize] = self.feedback_cl;
                self.d_bc_pos_l *= 0.5;
                self.d_bc_pos_l +=
                    f64::abs(self.feedback_cl * (self.feedback_cl * 0.25 - 0.5) * 0.5);
                d_bdly = f64::floor(self.d_bc_pos_l * f64::from(DSC_BUF)) as i32;
                d_bi = self.d_bc_pos_l * f64::from(DSC_BUF) - f64::from(d_bdly);
                self.feedback_cl = self.d_bc_l
                    [(self.d_bc_xl - d_bdly).rem_euclid(DSC_BUF) as usize]
                    * (1.0 - d_bi);
                d_bdly += 1;
                self.feedback_cl +=
                    self.d_bc_l[(self.d_bc_xl - d_bdly).rem_euclid(DSC_BUF) as usize] * d_bi;
                self.d_bc_xl += 1;
                if self.d_bc_xl < 0 || self.d_bc_xl >= DSC_BUF {
                    self.d_bc_xl = 0;
                }
                self.feedback_cl /= topd_b;
                self.feedback_or *= topd_b;
                self.feedback_or = self.feedback_or.clamp(-0.222, 0.222);
                self.d_bc_r[self.d_bc_xr as usize] = self.feedback_or;
                self.d_bc_pos_r *= 0.5;
                self.d_bc_pos_r +=
                    f64::abs(self.feedback_or * (self.feedback_or * 0.25 - 0.5) * 0.5);
                d_bdly = f64::floor(self.d_bc_pos_r * f64::from(DSC_BUF)) as i32;
                d_bi = self.d_bc_pos_r * f64::from(DSC_BUF) - f64::from(d_bdly);
                self.feedback_or = self.d_bc_r
                    [(self.d_bc_xr - d_bdly).rem_euclid(DSC_BUF) as usize]
                    * (1.0 - d_bi);
                d_bdly += 1;
                self.feedback_or +=
                    self.d_bc_r[(self.d_bc_xr - d_bdly).rem_euclid(DSC_BUF) as usize] * d_bi;
                self.d_bc_xr += 1;
                if self.d_bc_xr < 0 || self.d_bc_xr >= DSC_BUF {
                    self.d_bc_xr = 0;
                }
                self.feedback_or /= topd_b;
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
                self.feedback_dl *= topd_b;
                self.feedback_dl = self.feedback_dl.clamp(-0.222, 0.222);
                self.d_bd_l[self.d_bd_xl as usize] = self.feedback_dl;
                self.d_bd_pos_l *= 0.5;
                self.d_bd_pos_l +=
                    f64::abs(self.feedback_dl * (self.feedback_dl * 0.25 - 0.5) * 0.5);
                d_bdly = f64::floor(self.d_bd_pos_l * f64::from(DSC_BUF)) as i32;
                d_bi = self.d_bd_pos_l * f64::from(DSC_BUF) - f64::from(d_bdly);
                self.feedback_dl = self.d_bd_l
                    [(self.d_bd_xl - d_bdly).rem_euclid(DSC_BUF) as usize]
                    * (1.0 - d_bi);
                d_bdly += 1;
                self.feedback_dl +=
                    self.d_bd_l[(self.d_bd_xl - d_bdly).rem_euclid(DSC_BUF) as usize] * d_bi;
                self.d_bd_xl += 1;
                if self.d_bd_xl < 0 || self.d_bd_xl >= DSC_BUF {
                    self.d_bd_xl = 0;
                }
                self.feedback_dl /= topd_b;
                self.feedback_tr *= topd_b;
                self.feedback_tr = self.feedback_tr.clamp(-0.222, 0.222);
                self.d_bd_r[self.d_bd_xr as usize] = self.feedback_tr;
                self.d_bd_pos_r *= 0.5;
                self.d_bd_pos_r +=
                    f64::abs(self.feedback_tr * (self.feedback_tr * 0.25 - 0.5) * 0.5);
                d_bdly = f64::floor(self.d_bd_pos_r * f64::from(DSC_BUF)) as i32;
                d_bi = self.d_bd_pos_r * f64::from(DSC_BUF) - f64::from(d_bdly);
                self.feedback_tr = self.d_bd_r
                    [(self.d_bd_xr - d_bdly).rem_euclid(DSC_BUF) as usize]
                    * (1.0 - d_bi);
                d_bdly += 1;
                self.feedback_tr +=
                    self.d_bd_r[(self.d_bd_xr - d_bdly).rem_euclid(DSC_BUF) as usize] * d_bi;
                self.d_bd_xr += 1;
                if self.d_bd_xr < 0 || self.d_bd_xr >= DSC_BUF {
                    self.d_bd_xr = 0;
                }
                self.feedback_tr /= topd_b;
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
                self.feedback_el *= topd_b;
                self.feedback_el = self.feedback_el.clamp(-0.222, 0.222);
                self.d_be_l[self.d_be_xl as usize] = self.feedback_el;
                self.d_be_pos_l *= 0.5;
                self.d_be_pos_l +=
                    f64::abs(self.feedback_el * (self.feedback_el * 0.25 - 0.5) * 0.5);
                d_bdly = f64::floor(self.d_be_pos_l * f64::from(DSC_BUF)) as i32;
                d_bi = self.d_be_pos_l * f64::from(DSC_BUF) - f64::from(d_bdly);
                self.feedback_el = self.d_be_l
                    [(self.d_be_xl - d_bdly).rem_euclid(DSC_BUF) as usize]
                    * (1.0 - d_bi);
                d_bdly += 1;
                self.feedback_el +=
                    self.d_be_l[(self.d_be_xl - d_bdly).rem_euclid(DSC_BUF) as usize] * d_bi;
                self.d_be_xl += 1;
                if self.d_be_xl < 0 || self.d_be_xl >= DSC_BUF {
                    self.d_be_xl = 0;
                }
                self.feedback_el /= topd_b;
                self.feedback_yr *= topd_b;
                self.feedback_yr = self.feedback_yr.clamp(-0.222, 0.222);
                self.d_be_r[self.d_be_xr as usize] = self.feedback_yr;
                self.d_be_pos_r *= 0.5;
                self.d_be_pos_r +=
                    f64::abs(self.feedback_yr * (self.feedback_yr * 0.25 - 0.5) * 0.5);
                d_bdly = f64::floor(self.d_be_pos_r * f64::from(DSC_BUF)) as i32;
                d_bi = self.d_be_pos_r * f64::from(DSC_BUF) - f64::from(d_bdly);
                self.feedback_yr = self.d_be_r
                    [(self.d_be_xr - d_bdly).rem_euclid(DSC_BUF) as usize]
                    * (1.0 - d_bi);
                d_bdly += 1;
                self.feedback_yr +=
                    self.d_be_r[(self.d_be_xr - d_bdly).rem_euclid(DSC_BUF) as usize] * d_bi;
                self.d_be_xr += 1;
                if self.d_be_xr < 0 || self.d_be_xr >= DSC_BUF {
                    self.d_be_xr = 0;
                }
                self.feedback_yr /= topd_b;
                input_sample_l = (out_ul + out_vl + out_wl + out_xl + out_yl) * 0.0008;
                input_sample_r = (out_ar + out_fr + out_kr + out_pr + out_ur) * 0.0008;
                input_sample_l += self.bass_out_l.process(input_sample_l * 0.00186) * 32.0;
                input_sample_r += self.bass_out_r.process(input_sample_r * 0.00186) * 32.0;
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
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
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
