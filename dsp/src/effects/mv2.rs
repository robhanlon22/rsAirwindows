//! MV2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "MV2",
    "rsmvmw",
    &[
        Parameter::new("Depth", 0.5),
        Parameter::new("Bright", 0.5),
        Parameter::new("Regen", 0.5),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    last_ref_l: [f64; 7],
    last_ref_r: [f64; 7],
    cycle: i32,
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
    a_zl: Box<[f64]>,
    avg_al: f64,
    avg_bl: f64,
    avg_cl: f64,
    avg_dl: f64,
    avg_el: f64,
    avg_fl: f64,
    avg_gl: f64,
    avg_hl: f64,
    avg_il: f64,
    avg_jl: f64,
    avg_kl: f64,
    avg_ll: f64,
    avg_ml: f64,
    avg_nl: f64,
    avg_ol: f64,
    avg_pl: f64,
    avg_ql: f64,
    avg_rl: f64,
    avg_sl: f64,
    avg_tl: f64,
    avg_ul: f64,
    avg_vl: f64,
    avg_wl: f64,
    avg_xl: f64,
    avg_yl: f64,
    avg_zl: f64,
    feedback_l: f64,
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
    a_zr: Box<[f64]>,
    avg_ar: f64,
    avg_br: f64,
    avg_cr: f64,
    avg_dr: f64,
    avg_er: f64,
    avg_fr: f64,
    avg_gr: f64,
    avg_hr: f64,
    avg_ir: f64,
    avg_jr: f64,
    avg_kr: f64,
    avg_lr: f64,
    avg_mr: f64,
    avg_nr: f64,
    avg_or: f64,
    avg_pr: f64,
    avg_qr: f64,
    avg_rr: f64,
    avg_sr: f64,
    avg_tr: f64,
    avg_ur: f64,
    avg_vr: f64,
    avg_wr: f64,
    avg_xr: f64,
    avg_yr: f64,
    avg_zr: f64,
    feedback_r: f64,
    alp_a: i32,
    delay_a: i32,
    alp_b: i32,
    delay_b: i32,
    alp_c: i32,
    delay_c: i32,
    alp_d: i32,
    delay_d: i32,
    alp_e: i32,
    delay_e: i32,
    alp_f: i32,
    delay_f: i32,
    alp_g: i32,
    delay_g: i32,
    alp_h: i32,
    delay_h: i32,
    alp_i: i32,
    delay_i: i32,
    alp_j: i32,
    delay_j: i32,
    alp_k: i32,
    delay_k: i32,
    alp_l: i32,
    delay_l: i32,
    alp_m: i32,
    delay_m: i32,
    alp_n: i32,
    delay_n: i32,
    alp_o: i32,
    delay_o: i32,
    alp_p: i32,
    delay_p: i32,
    alp_q: i32,
    delay_q: i32,
    alp_r: i32,
    delay_r: i32,
    alp_s: i32,
    delay_s: i32,
    alp_t: i32,
    delay_t: i32,
    alp_u: i32,
    delay_u: i32,
    alp_v: i32,
    delay_v: i32,
    alp_w: i32,
    delay_w: i32,
    alp_x: i32,
    delay_x: i32,
    alp_y: i32,
    delay_y: i32,
    alp_z: i32,
    delay_z: i32,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        let mut state = Self {
            noise: crate::noise::Stereo::default(),
            last_ref_l: [0.0; 7],
            last_ref_r: [0.0; 7],
            cycle: 0,
            a_al: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_al), 0.0, 15150),
            a_bl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_bl), 0.0, 14618),
            a_cl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_cl), 0.0, 14358),
            a_dl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_dl), 0.0, 13818),
            a_el: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_el), 0.0, 13562),
            a_fl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_fl), 0.0, 13046),
            a_gl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_gl), 0.0, 11966),
            a_hl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_hl), 0.0, 11130),
            a_il: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_il), 0.0, 10598),
            a_jl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_jl), 0.0, 9810),
            a_kl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_kl), 0.0, 9522),
            a_ll: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ll), 0.0, 8982),
            a_ml: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ml), 0.0, 8786),
            a_nl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_nl), 0.0, 8462),
            a_ol: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ol), 0.0, 8310),
            a_pl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_pl), 0.0, 7982),
            a_ql: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ql), 0.0, 7322),
            a_rl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_rl), 0.0, 6818),
            a_sl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_sl), 0.0, 6506),
            a_tl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_tl), 0.0, 6002),
            a_ul: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ul), 0.0, 5838),
            a_vl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_vl), 0.0, 5502),
            a_wl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_wl), 0.0, 5010),
            a_xl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_xl), 0.0, 4850),
            a_yl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_yl), 0.0, 4296),
            a_zl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_zl), 0.0, 4180),
            avg_al: 0.0,
            avg_bl: 0.0,
            avg_cl: 0.0,
            avg_dl: 0.0,
            avg_el: 0.0,
            avg_fl: 0.0,
            avg_gl: 0.0,
            avg_hl: 0.0,
            avg_il: 0.0,
            avg_jl: 0.0,
            avg_kl: 0.0,
            avg_ll: 0.0,
            avg_ml: 0.0,
            avg_nl: 0.0,
            avg_ol: 0.0,
            avg_pl: 0.0,
            avg_ql: 0.0,
            avg_rl: 0.0,
            avg_sl: 0.0,
            avg_tl: 0.0,
            avg_ul: 0.0,
            avg_vl: 0.0,
            avg_wl: 0.0,
            avg_xl: 0.0,
            avg_yl: 0.0,
            avg_zl: 0.0,
            feedback_l: 0.0,
            a_ar: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ar), 0.0, 15150),
            a_br: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_br), 0.0, 14618),
            a_cr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_cr), 0.0, 14358),
            a_dr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_dr), 0.0, 13818),
            a_er: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_er), 0.0, 13562),
            a_fr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_fr), 0.0, 13046),
            a_gr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_gr), 0.0, 11966),
            a_hr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_hr), 0.0, 11130),
            a_ir: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ir), 0.0, 10598),
            a_jr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_jr), 0.0, 9810),
            a_kr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_kr), 0.0, 9522),
            a_lr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_lr), 0.0, 8982),
            a_mr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_mr), 0.0, 8786),
            a_nr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_nr), 0.0, 8462),
            a_or: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_or), 0.0, 8310),
            a_pr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_pr), 0.0, 7982),
            a_qr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_qr), 0.0, 7322),
            a_rr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_rr), 0.0, 6818),
            a_sr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_sr), 0.0, 6506),
            a_tr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_tr), 0.0, 6002),
            a_ur: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ur), 0.0, 5838),
            a_vr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_vr), 0.0, 5502),
            a_wr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_wr), 0.0, 5010),
            a_xr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_xr), 0.0, 4850),
            a_yr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_yr), 0.0, 4296),
            a_zr: crate::buffer(old.map(|s| &mut s.a_zr), 0.0, 4180),
            avg_ar: 0.0,
            avg_br: 0.0,
            avg_cr: 0.0,
            avg_dr: 0.0,
            avg_er: 0.0,
            avg_fr: 0.0,
            avg_gr: 0.0,
            avg_hr: 0.0,
            avg_ir: 0.0,
            avg_jr: 0.0,
            avg_kr: 0.0,
            avg_lr: 0.0,
            avg_mr: 0.0,
            avg_nr: 0.0,
            avg_or: 0.0,
            avg_pr: 0.0,
            avg_qr: 0.0,
            avg_rr: 0.0,
            avg_sr: 0.0,
            avg_tr: 0.0,
            avg_ur: 0.0,
            avg_vr: 0.0,
            avg_wr: 0.0,
            avg_xr: 0.0,
            avg_yr: 0.0,
            avg_zr: 0.0,
            feedback_r: 0.0,
            alp_a: 1,
            delay_a: 7573,
            alp_b: 1,
            delay_b: 7307,
            alp_c: 1,
            delay_c: 7177,
            alp_d: 1,
            delay_d: 6907,
            alp_e: 1,
            delay_e: 6779,
            alp_f: 1,
            delay_f: 6521,
            alp_g: 1,
            delay_g: 5981,
            alp_h: 1,
            delay_h: 5563,
            alp_i: 1,
            delay_i: 5297,
            alp_j: 1,
            delay_j: 4903,
            alp_k: 1,
            delay_k: 4759,
            alp_l: 1,
            delay_l: 4489,
            alp_m: 1,
            delay_m: 4391,
            alp_n: 1,
            delay_n: 4229,
            alp_o: 1,
            delay_o: 4153,
            alp_p: 1,
            delay_p: 3989,
            alp_q: 1,
            delay_q: 3659,
            alp_r: 1,
            delay_r: 3407,
            alp_s: 1,
            delay_s: 3251,
            alp_t: 1,
            delay_t: 2999,
            alp_u: 1,
            delay_u: 2917,
            alp_v: 1,
            delay_v: 2749,
            alp_w: 1,
            delay_w: 2503,
            alp_x: 1,
            delay_x: 2423,
            alp_y: 1,
            delay_y: 2146,
            alp_z: 1,
            delay_z: 2088,
        };
        let mut count: i32;
        {
            count = 0;
            while count < 6 {
                state.last_ref_l[count as usize] = 0.0;
                state.last_ref_r[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 15149 {
                state.a_al[count as usize] = 0.0;
                state.a_ar[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 14617 {
                state.a_bl[count as usize] = 0.0;
                state.a_br[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 14357 {
                state.a_cl[count as usize] = 0.0;
                state.a_cr[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 13817 {
                state.a_dl[count as usize] = 0.0;
                state.a_dr[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 13561 {
                state.a_el[count as usize] = 0.0;
                state.a_er[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 13045 {
                state.a_fl[count as usize] = 0.0;
                state.a_fr[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 11965 {
                state.a_gl[count as usize] = 0.0;
                state.a_gr[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 11129 {
                state.a_hl[count as usize] = 0.0;
                state.a_hr[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 10597 {
                state.a_il[count as usize] = 0.0;
                state.a_ir[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 9809 {
                state.a_jl[count as usize] = 0.0;
                state.a_jr[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 9521 {
                state.a_kl[count as usize] = 0.0;
                state.a_kr[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 8981 {
                state.a_ll[count as usize] = 0.0;
                state.a_lr[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 8785 {
                state.a_ml[count as usize] = 0.0;
                state.a_mr[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 8461 {
                state.a_nl[count as usize] = 0.0;
                state.a_nr[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 8309 {
                state.a_ol[count as usize] = 0.0;
                state.a_or[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 7981 {
                state.a_pl[count as usize] = 0.0;
                state.a_pr[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 7321 {
                state.a_ql[count as usize] = 0.0;
                state.a_qr[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 6817 {
                state.a_rl[count as usize] = 0.0;
                state.a_rr[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 6505 {
                state.a_sl[count as usize] = 0.0;
                state.a_sr[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 6001 {
                state.a_tl[count as usize] = 0.0;
                state.a_tr[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 5837 {
                state.a_ul[count as usize] = 0.0;
                state.a_ur[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 5501 {
                state.a_vl[count as usize] = 0.0;
                state.a_vr[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 5009 {
                state.a_wl[count as usize] = 0.0;
                state.a_wr[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 4849 {
                state.a_xl[count as usize] = 0.0;
                state.a_xr[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 4295 {
                state.a_yl[count as usize] = 0.0;
                state.a_yr[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 4179 {
                state.a_zl[count as usize] = 0.0;
                state.a_zr[count as usize] = 0.0;
                count += 1;
            }
        }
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
        let &[control_depth, control_bright, control_regen, control_output, control_dry_wet] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let mut cycle_end: i32 = f64::floor(overallscale) as i32;
        cycle_end = cycle_end.clamp(1, 4);
        if self.cycle > cycle_end - 1 {
            self.cycle = cycle_end - 1;
        }
        let mut allpasstemp: i32;
        let mut avgtemp: f64;
        let stage: i32 = (f64::from(control_depth) * 27.0) as i32;
        let damp: i32 = ((1.0 - f64::from(control_bright)) * f64::from(stage)) as i32;
        let mut feedbacklevel = f64::from(control_regen);
        if feedbacklevel <= 0.0625 {
            feedbacklevel = 0.0;
        }
        if feedbacklevel > 0.0625 && feedbacklevel <= 0.125 {
            feedbacklevel = 0.0625;
        }
        if feedbacklevel > 0.125 && feedbacklevel <= 0.25 {
            feedbacklevel = 0.125;
        }
        if feedbacklevel > 0.25 && feedbacklevel <= 0.5 {
            feedbacklevel = 0.25;
        }
        if feedbacklevel > 0.5 && feedbacklevel <= 0.99 {
            feedbacklevel = 0.5;
        }
        if feedbacklevel > 0.99 {
            feedbacklevel = 1.0;
        }
        let gain = f64::from(control_output);
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            self.cycle += 1;
            if self.cycle == cycle_end {
                input_sample_l += self.feedback_l;
                input_sample_r += self.feedback_r;
                input_sample_l = f64::sin(input_sample_l);
                input_sample_r = f64::sin(input_sample_r);
                {
                    let selector = stage;
                    let mut active = false;
                    active |= selector == 27;
                    active |= selector == 26;
                    if active {
                        allpasstemp = self.alp_a - 1;
                        if allpasstemp < 0 || allpasstemp > self.delay_a {
                            allpasstemp = self.delay_a;
                        }
                        input_sample_l -= self.a_al[allpasstemp as usize] * 0.5;
                        self.a_al[self.alp_a as usize] = input_sample_l;
                        input_sample_l *= 0.5;
                        input_sample_r -= self.a_ar[allpasstemp as usize] * 0.5;
                        self.a_ar[self.alp_a as usize] = input_sample_r;
                        input_sample_r *= 0.5;
                        self.alp_a -= 1;
                        if self.alp_a < 0 || self.alp_a > self.delay_a {
                            self.alp_a = self.delay_a;
                        }
                        input_sample_l += self.a_al[self.alp_a as usize];
                        input_sample_r += self.a_ar[self.alp_a as usize];
                        if damp > 26 {
                            avgtemp = input_sample_l;
                            input_sample_l += self.avg_al;
                            input_sample_l *= 0.5;
                            self.avg_al = avgtemp;
                            avgtemp = input_sample_r;
                            input_sample_r += self.avg_ar;
                            input_sample_r *= 0.5;
                            self.avg_ar = avgtemp;
                        }
                    }
                    active |= selector == 25;
                    if active {
                        allpasstemp = self.alp_b - 1;
                        if allpasstemp < 0 || allpasstemp > self.delay_b {
                            allpasstemp = self.delay_b;
                        }
                        input_sample_l -= self.a_bl[allpasstemp as usize] * 0.5;
                        self.a_bl[self.alp_b as usize] = input_sample_l;
                        input_sample_l *= 0.5;
                        input_sample_r -= self.a_br[allpasstemp as usize] * 0.5;
                        self.a_br[self.alp_b as usize] = input_sample_r;
                        input_sample_r *= 0.5;
                        self.alp_b -= 1;
                        if self.alp_b < 0 || self.alp_b > self.delay_b {
                            self.alp_b = self.delay_b;
                        }
                        input_sample_l += self.a_bl[self.alp_b as usize];
                        input_sample_r += self.a_br[self.alp_b as usize];
                        if damp > 25 {
                            avgtemp = input_sample_l;
                            input_sample_l += self.avg_bl;
                            input_sample_l *= 0.5;
                            self.avg_bl = avgtemp;
                            avgtemp = input_sample_r;
                            input_sample_r += self.avg_br;
                            input_sample_r *= 0.5;
                            self.avg_br = avgtemp;
                        }
                    }
                    active |= selector == 24;
                    if active {
                        allpasstemp = self.alp_c - 1;
                        if allpasstemp < 0 || allpasstemp > self.delay_c {
                            allpasstemp = self.delay_c;
                        }
                        input_sample_l -= self.a_cl[allpasstemp as usize] * 0.5;
                        self.a_cl[self.alp_c as usize] = input_sample_l;
                        input_sample_l *= 0.5;
                        input_sample_r -= self.a_cr[allpasstemp as usize] * 0.5;
                        self.a_cr[self.alp_c as usize] = input_sample_r;
                        input_sample_r *= 0.5;
                        self.alp_c -= 1;
                        if self.alp_c < 0 || self.alp_c > self.delay_c {
                            self.alp_c = self.delay_c;
                        }
                        input_sample_l += self.a_cl[self.alp_c as usize];
                        input_sample_r += self.a_cr[self.alp_c as usize];
                        if damp > 24 {
                            avgtemp = input_sample_l;
                            input_sample_l += self.avg_cl;
                            input_sample_l *= 0.5;
                            self.avg_cl = avgtemp;
                            avgtemp = input_sample_r;
                            input_sample_r += self.avg_cr;
                            input_sample_r *= 0.5;
                            self.avg_cr = avgtemp;
                        }
                    }
                    active |= selector == 23;
                    if active {
                        allpasstemp = self.alp_d - 1;
                        if allpasstemp < 0 || allpasstemp > self.delay_d {
                            allpasstemp = self.delay_d;
                        }
                        input_sample_l -= self.a_dl[allpasstemp as usize] * 0.5;
                        self.a_dl[self.alp_d as usize] = input_sample_l;
                        input_sample_l *= 0.5;
                        input_sample_r -= self.a_dr[allpasstemp as usize] * 0.5;
                        self.a_dr[self.alp_d as usize] = input_sample_r;
                        input_sample_r *= 0.5;
                        self.alp_d -= 1;
                        if self.alp_d < 0 || self.alp_d > self.delay_d {
                            self.alp_d = self.delay_d;
                        }
                        input_sample_l += self.a_dl[self.alp_d as usize];
                        input_sample_r += self.a_dr[self.alp_d as usize];
                        if damp > 23 {
                            avgtemp = input_sample_l;
                            input_sample_l += self.avg_dl;
                            input_sample_l *= 0.5;
                            self.avg_dl = avgtemp;
                            avgtemp = input_sample_r;
                            input_sample_r += self.avg_dr;
                            input_sample_r *= 0.5;
                            self.avg_dr = avgtemp;
                        }
                    }
                    active |= selector == 22;
                    if active {
                        allpasstemp = self.alp_e - 1;
                        if allpasstemp < 0 || allpasstemp > self.delay_e {
                            allpasstemp = self.delay_e;
                        }
                        input_sample_l -= self.a_el[allpasstemp as usize] * 0.5;
                        self.a_el[self.alp_e as usize] = input_sample_l;
                        input_sample_l *= 0.5;
                        input_sample_r -= self.a_er[allpasstemp as usize] * 0.5;
                        self.a_er[self.alp_e as usize] = input_sample_r;
                        input_sample_r *= 0.5;
                        self.alp_e -= 1;
                        if self.alp_e < 0 || self.alp_e > self.delay_e {
                            self.alp_e = self.delay_e;
                        }
                        input_sample_l += self.a_el[self.alp_e as usize];
                        input_sample_r += self.a_er[self.alp_e as usize];
                        if damp > 22 {
                            avgtemp = input_sample_l;
                            input_sample_l += self.avg_el;
                            input_sample_l *= 0.5;
                            self.avg_el = avgtemp;
                            avgtemp = input_sample_r;
                            input_sample_r += self.avg_er;
                            input_sample_r *= 0.5;
                            self.avg_er = avgtemp;
                        }
                    }
                    active |= selector == 21;
                    if active {
                        allpasstemp = self.alp_f - 1;
                        if allpasstemp < 0 || allpasstemp > self.delay_f {
                            allpasstemp = self.delay_f;
                        }
                        input_sample_l -= self.a_fl[allpasstemp as usize] * 0.5;
                        self.a_fl[self.alp_f as usize] = input_sample_l;
                        input_sample_l *= 0.5;
                        input_sample_r -= self.a_fr[allpasstemp as usize] * 0.5;
                        self.a_fr[self.alp_f as usize] = input_sample_r;
                        input_sample_r *= 0.5;
                        self.alp_f -= 1;
                        if self.alp_f < 0 || self.alp_f > self.delay_f {
                            self.alp_f = self.delay_f;
                        }
                        input_sample_l += self.a_fl[self.alp_f as usize];
                        input_sample_r += self.a_fr[self.alp_f as usize];
                        if damp > 21 {
                            avgtemp = input_sample_l;
                            input_sample_l += self.avg_fl;
                            input_sample_l *= 0.5;
                            self.avg_fl = avgtemp;
                            avgtemp = input_sample_r;
                            input_sample_r += self.avg_fr;
                            input_sample_r *= 0.5;
                            self.avg_fr = avgtemp;
                        }
                    }
                    active |= selector == 20;
                    if active {
                        allpasstemp = self.alp_g - 1;
                        if allpasstemp < 0 || allpasstemp > self.delay_g {
                            allpasstemp = self.delay_g;
                        }
                        input_sample_l -= self.a_gl[allpasstemp as usize] * 0.5;
                        self.a_gl[self.alp_g as usize] = input_sample_l;
                        input_sample_l *= 0.5;
                        input_sample_r -= self.a_gr[allpasstemp as usize] * 0.5;
                        self.a_gr[self.alp_g as usize] = input_sample_r;
                        input_sample_r *= 0.5;
                        self.alp_g -= 1;
                        if self.alp_g < 0 || self.alp_g > self.delay_g {
                            self.alp_g = self.delay_g;
                        }
                        input_sample_l += self.a_gl[self.alp_g as usize];
                        input_sample_r += self.a_gr[self.alp_g as usize];
                        if damp > 20 {
                            avgtemp = input_sample_l;
                            input_sample_l += self.avg_gl;
                            input_sample_l *= 0.5;
                            self.avg_gl = avgtemp;
                            avgtemp = input_sample_r;
                            input_sample_r += self.avg_gr;
                            input_sample_r *= 0.5;
                            self.avg_gr = avgtemp;
                        }
                    }
                    active |= selector == 19;
                    if active {
                        allpasstemp = self.alp_h - 1;
                        if allpasstemp < 0 || allpasstemp > self.delay_h {
                            allpasstemp = self.delay_h;
                        }
                        input_sample_l -= self.a_hl[allpasstemp as usize] * 0.5;
                        self.a_hl[self.alp_h as usize] = input_sample_l;
                        input_sample_l *= 0.5;
                        input_sample_r -= self.a_hr[allpasstemp as usize] * 0.5;
                        self.a_hr[self.alp_h as usize] = input_sample_r;
                        input_sample_r *= 0.5;
                        self.alp_h -= 1;
                        if self.alp_h < 0 || self.alp_h > self.delay_h {
                            self.alp_h = self.delay_h;
                        }
                        input_sample_l += self.a_hl[self.alp_h as usize];
                        input_sample_r += self.a_hr[self.alp_h as usize];
                        if damp > 19 {
                            avgtemp = input_sample_l;
                            input_sample_l += self.avg_hl;
                            input_sample_l *= 0.5;
                            self.avg_hl = avgtemp;
                            avgtemp = input_sample_r;
                            input_sample_r += self.avg_hr;
                            input_sample_r *= 0.5;
                            self.avg_hr = avgtemp;
                        }
                    }
                    active |= selector == 18;
                    if active {
                        allpasstemp = self.alp_i - 1;
                        if allpasstemp < 0 || allpasstemp > self.delay_i {
                            allpasstemp = self.delay_i;
                        }
                        input_sample_l -= self.a_il[allpasstemp as usize] * 0.5;
                        self.a_il[self.alp_i as usize] = input_sample_l;
                        input_sample_l *= 0.5;
                        input_sample_r -= self.a_ir[allpasstemp as usize] * 0.5;
                        self.a_ir[self.alp_i as usize] = input_sample_r;
                        input_sample_r *= 0.5;
                        self.alp_i -= 1;
                        if self.alp_i < 0 || self.alp_i > self.delay_i {
                            self.alp_i = self.delay_i;
                        }
                        input_sample_l += self.a_il[self.alp_i as usize];
                        input_sample_r += self.a_ir[self.alp_i as usize];
                        if damp > 18 {
                            avgtemp = input_sample_l;
                            input_sample_l += self.avg_il;
                            input_sample_l *= 0.5;
                            self.avg_il = avgtemp;
                            avgtemp = input_sample_r;
                            input_sample_r += self.avg_ir;
                            input_sample_r *= 0.5;
                            self.avg_ir = avgtemp;
                        }
                    }
                    active |= selector == 17;
                    if active {
                        allpasstemp = self.alp_j - 1;
                        if allpasstemp < 0 || allpasstemp > self.delay_j {
                            allpasstemp = self.delay_j;
                        }
                        input_sample_l -= self.a_jl[allpasstemp as usize] * 0.5;
                        self.a_jl[self.alp_j as usize] = input_sample_l;
                        input_sample_l *= 0.5;
                        input_sample_r -= self.a_jr[allpasstemp as usize] * 0.5;
                        self.a_jr[self.alp_j as usize] = input_sample_r;
                        input_sample_r *= 0.5;
                        self.alp_j -= 1;
                        if self.alp_j < 0 || self.alp_j > self.delay_j {
                            self.alp_j = self.delay_j;
                        }
                        input_sample_l += self.a_jl[self.alp_j as usize];
                        input_sample_r += self.a_jr[self.alp_j as usize];
                        if damp > 17 {
                            avgtemp = input_sample_l;
                            input_sample_l += self.avg_jl;
                            input_sample_l *= 0.5;
                            self.avg_jl = avgtemp;
                            avgtemp = input_sample_r;
                            input_sample_r += self.avg_jr;
                            input_sample_r *= 0.5;
                            self.avg_jr = avgtemp;
                        }
                    }
                    active |= selector == 16;
                    if active {
                        allpasstemp = self.alp_k - 1;
                        if allpasstemp < 0 || allpasstemp > self.delay_k {
                            allpasstemp = self.delay_k;
                        }
                        input_sample_l -= self.a_kl[allpasstemp as usize] * 0.5;
                        self.a_kl[self.alp_k as usize] = input_sample_l;
                        input_sample_l *= 0.5;
                        input_sample_r -= self.a_kr[allpasstemp as usize] * 0.5;
                        self.a_kr[self.alp_k as usize] = input_sample_r;
                        input_sample_r *= 0.5;
                        self.alp_k -= 1;
                        if self.alp_k < 0 || self.alp_k > self.delay_k {
                            self.alp_k = self.delay_k;
                        }
                        input_sample_l += self.a_kl[self.alp_k as usize];
                        input_sample_r += self.a_kr[self.alp_k as usize];
                        if damp > 16 {
                            avgtemp = input_sample_l;
                            input_sample_l += self.avg_kl;
                            input_sample_l *= 0.5;
                            self.avg_kl = avgtemp;
                            avgtemp = input_sample_r;
                            input_sample_r += self.avg_kr;
                            input_sample_r *= 0.5;
                            self.avg_kr = avgtemp;
                        }
                    }
                    active |= selector == 15;
                    if active {
                        allpasstemp = self.alp_l - 1;
                        if allpasstemp < 0 || allpasstemp > self.delay_l {
                            allpasstemp = self.delay_l;
                        }
                        input_sample_l -= self.a_ll[allpasstemp as usize] * 0.5;
                        self.a_ll[self.alp_l as usize] = input_sample_l;
                        input_sample_l *= 0.5;
                        input_sample_r -= self.a_lr[allpasstemp as usize] * 0.5;
                        self.a_lr[self.alp_l as usize] = input_sample_r;
                        input_sample_r *= 0.5;
                        self.alp_l -= 1;
                        if self.alp_l < 0 || self.alp_l > self.delay_l {
                            self.alp_l = self.delay_l;
                        }
                        input_sample_l += self.a_ll[self.alp_l as usize];
                        input_sample_r += self.a_lr[self.alp_l as usize];
                        if damp > 15 {
                            avgtemp = input_sample_l;
                            input_sample_l += self.avg_ll;
                            input_sample_l *= 0.5;
                            self.avg_ll = avgtemp;
                            avgtemp = input_sample_r;
                            input_sample_r += self.avg_lr;
                            input_sample_r *= 0.5;
                            self.avg_lr = avgtemp;
                        }
                    }
                    active |= selector == 14;
                    if active {
                        allpasstemp = self.alp_m - 1;
                        if allpasstemp < 0 || allpasstemp > self.delay_m {
                            allpasstemp = self.delay_m;
                        }
                        input_sample_l -= self.a_ml[allpasstemp as usize] * 0.5;
                        self.a_ml[self.alp_m as usize] = input_sample_l;
                        input_sample_l *= 0.5;
                        input_sample_r -= self.a_mr[allpasstemp as usize] * 0.5;
                        self.a_mr[self.alp_m as usize] = input_sample_r;
                        input_sample_r *= 0.5;
                        self.alp_m -= 1;
                        if self.alp_m < 0 || self.alp_m > self.delay_m {
                            self.alp_m = self.delay_m;
                        }
                        input_sample_l += self.a_ml[self.alp_m as usize];
                        input_sample_r += self.a_mr[self.alp_m as usize];
                        if damp > 14 {
                            avgtemp = input_sample_l;
                            input_sample_l += self.avg_ml;
                            input_sample_l *= 0.5;
                            self.avg_ml = avgtemp;
                            avgtemp = input_sample_r;
                            input_sample_r += self.avg_mr;
                            input_sample_r *= 0.5;
                            self.avg_mr = avgtemp;
                        }
                    }
                    active |= selector == 13;
                    if active {
                        allpasstemp = self.alp_n - 1;
                        if allpasstemp < 0 || allpasstemp > self.delay_n {
                            allpasstemp = self.delay_n;
                        }
                        input_sample_l -= self.a_nl[allpasstemp as usize] * 0.5;
                        self.a_nl[self.alp_n as usize] = input_sample_l;
                        input_sample_l *= 0.5;
                        input_sample_r -= self.a_nr[allpasstemp as usize] * 0.5;
                        self.a_nr[self.alp_n as usize] = input_sample_r;
                        input_sample_r *= 0.5;
                        self.alp_n -= 1;
                        if self.alp_n < 0 || self.alp_n > self.delay_n {
                            self.alp_n = self.delay_n;
                        }
                        input_sample_l += self.a_nl[self.alp_n as usize];
                        input_sample_r += self.a_nr[self.alp_n as usize];
                        if damp > 13 {
                            avgtemp = input_sample_l;
                            input_sample_l += self.avg_nl;
                            input_sample_l *= 0.5;
                            self.avg_nl = avgtemp;
                            avgtemp = input_sample_r;
                            input_sample_r += self.avg_nr;
                            input_sample_r *= 0.5;
                            self.avg_nr = avgtemp;
                        }
                    }
                    active |= selector == 12;
                    if active {
                        allpasstemp = self.alp_o - 1;
                        if allpasstemp < 0 || allpasstemp > self.delay_o {
                            allpasstemp = self.delay_o;
                        }
                        input_sample_l -= self.a_ol[allpasstemp as usize] * 0.5;
                        self.a_ol[self.alp_o as usize] = input_sample_l;
                        input_sample_l *= 0.5;
                        input_sample_r -= self.a_or[allpasstemp as usize] * 0.5;
                        self.a_or[self.alp_o as usize] = input_sample_r;
                        input_sample_r *= 0.5;
                        self.alp_o -= 1;
                        if self.alp_o < 0 || self.alp_o > self.delay_o {
                            self.alp_o = self.delay_o;
                        }
                        input_sample_l += self.a_ol[self.alp_o as usize];
                        input_sample_r += self.a_or[self.alp_o as usize];
                        if damp > 12 {
                            avgtemp = input_sample_l;
                            input_sample_l += self.avg_ol;
                            input_sample_l *= 0.5;
                            self.avg_ol = avgtemp;
                            avgtemp = input_sample_r;
                            input_sample_r += self.avg_or;
                            input_sample_r *= 0.5;
                            self.avg_or = avgtemp;
                        }
                    }
                    active |= selector == 11;
                    if active {
                        allpasstemp = self.alp_p - 1;
                        if allpasstemp < 0 || allpasstemp > self.delay_p {
                            allpasstemp = self.delay_p;
                        }
                        input_sample_l -= self.a_pl[allpasstemp as usize] * 0.5;
                        self.a_pl[self.alp_p as usize] = input_sample_l;
                        input_sample_l *= 0.5;
                        input_sample_r -= self.a_pr[allpasstemp as usize] * 0.5;
                        self.a_pr[self.alp_p as usize] = input_sample_r;
                        input_sample_r *= 0.5;
                        self.alp_p -= 1;
                        if self.alp_p < 0 || self.alp_p > self.delay_p {
                            self.alp_p = self.delay_p;
                        }
                        input_sample_l += self.a_pl[self.alp_p as usize];
                        input_sample_r += self.a_pr[self.alp_p as usize];
                        if damp > 11 {
                            avgtemp = input_sample_l;
                            input_sample_l += self.avg_pl;
                            input_sample_l *= 0.5;
                            self.avg_pl = avgtemp;
                            avgtemp = input_sample_r;
                            input_sample_r += self.avg_pr;
                            input_sample_r *= 0.5;
                            self.avg_pr = avgtemp;
                        }
                    }
                    active |= selector == 10;
                    if active {
                        allpasstemp = self.alp_q - 1;
                        if allpasstemp < 0 || allpasstemp > self.delay_q {
                            allpasstemp = self.delay_q;
                        }
                        input_sample_l -= self.a_ql[allpasstemp as usize] * 0.5;
                        self.a_ql[self.alp_q as usize] = input_sample_l;
                        input_sample_l *= 0.5;
                        input_sample_r -= self.a_qr[allpasstemp as usize] * 0.5;
                        self.a_qr[self.alp_q as usize] = input_sample_r;
                        input_sample_r *= 0.5;
                        self.alp_q -= 1;
                        if self.alp_q < 0 || self.alp_q > self.delay_q {
                            self.alp_q = self.delay_q;
                        }
                        input_sample_l += self.a_ql[self.alp_q as usize];
                        input_sample_r += self.a_qr[self.alp_q as usize];
                        if damp > 10 {
                            avgtemp = input_sample_l;
                            input_sample_l += self.avg_ql;
                            input_sample_l *= 0.5;
                            self.avg_ql = avgtemp;
                            avgtemp = input_sample_r;
                            input_sample_r += self.avg_qr;
                            input_sample_r *= 0.5;
                            self.avg_qr = avgtemp;
                        }
                    }
                    active |= selector == 9;
                    if active {
                        allpasstemp = self.alp_r - 1;
                        if allpasstemp < 0 || allpasstemp > self.delay_r {
                            allpasstemp = self.delay_r;
                        }
                        input_sample_l -= self.a_rl[allpasstemp as usize] * 0.5;
                        self.a_rl[self.alp_r as usize] = input_sample_l;
                        input_sample_l *= 0.5;
                        input_sample_r -= self.a_rr[allpasstemp as usize] * 0.5;
                        self.a_rr[self.alp_r as usize] = input_sample_r;
                        input_sample_r *= 0.5;
                        self.alp_r -= 1;
                        if self.alp_r < 0 || self.alp_r > self.delay_r {
                            self.alp_r = self.delay_r;
                        }
                        input_sample_l += self.a_rl[self.alp_r as usize];
                        input_sample_r += self.a_rr[self.alp_r as usize];
                        if damp > 9 {
                            avgtemp = input_sample_l;
                            input_sample_l += self.avg_rl;
                            input_sample_l *= 0.5;
                            self.avg_rl = avgtemp;
                            avgtemp = input_sample_r;
                            input_sample_r += self.avg_rr;
                            input_sample_r *= 0.5;
                            self.avg_rr = avgtemp;
                        }
                    }
                    active |= selector == 8;
                    if active {
                        allpasstemp = self.alp_s - 1;
                        if allpasstemp < 0 || allpasstemp > self.delay_s {
                            allpasstemp = self.delay_s;
                        }
                        input_sample_l -= self.a_sl[allpasstemp as usize] * 0.5;
                        self.a_sl[self.alp_s as usize] = input_sample_l;
                        input_sample_l *= 0.5;
                        input_sample_r -= self.a_sr[allpasstemp as usize] * 0.5;
                        self.a_sr[self.alp_s as usize] = input_sample_r;
                        input_sample_r *= 0.5;
                        self.alp_s -= 1;
                        if self.alp_s < 0 || self.alp_s > self.delay_s {
                            self.alp_s = self.delay_s;
                        }
                        input_sample_l += self.a_sl[self.alp_s as usize];
                        input_sample_r += self.a_sr[self.alp_s as usize];
                        if damp > 8 {
                            avgtemp = input_sample_l;
                            input_sample_l += self.avg_sl;
                            input_sample_l *= 0.5;
                            self.avg_sl = avgtemp;
                            avgtemp = input_sample_r;
                            input_sample_r += self.avg_sr;
                            input_sample_r *= 0.5;
                            self.avg_sr = avgtemp;
                        }
                    }
                    active |= selector == 7;
                    if active {
                        allpasstemp = self.alp_t - 1;
                        if allpasstemp < 0 || allpasstemp > self.delay_t {
                            allpasstemp = self.delay_t;
                        }
                        input_sample_l -= self.a_tl[allpasstemp as usize] * 0.5;
                        self.a_tl[self.alp_t as usize] = input_sample_l;
                        input_sample_l *= 0.5;
                        input_sample_r -= self.a_tr[allpasstemp as usize] * 0.5;
                        self.a_tr[self.alp_t as usize] = input_sample_r;
                        input_sample_r *= 0.5;
                        self.alp_t -= 1;
                        if self.alp_t < 0 || self.alp_t > self.delay_t {
                            self.alp_t = self.delay_t;
                        }
                        input_sample_l += self.a_tl[self.alp_t as usize];
                        input_sample_r += self.a_tr[self.alp_t as usize];
                        if damp > 7 {
                            avgtemp = input_sample_l;
                            input_sample_l += self.avg_tl;
                            input_sample_l *= 0.5;
                            self.avg_tl = avgtemp;
                            avgtemp = input_sample_r;
                            input_sample_r += self.avg_tr;
                            input_sample_r *= 0.5;
                            self.avg_tr = avgtemp;
                        }
                    }
                    active |= selector == 6;
                    if active {
                        allpasstemp = self.alp_u - 1;
                        if allpasstemp < 0 || allpasstemp > self.delay_u {
                            allpasstemp = self.delay_u;
                        }
                        input_sample_l -= self.a_ul[allpasstemp as usize] * 0.5;
                        self.a_ul[self.alp_u as usize] = input_sample_l;
                        input_sample_l *= 0.5;
                        input_sample_r -= self.a_ur[allpasstemp as usize] * 0.5;
                        self.a_ur[self.alp_u as usize] = input_sample_r;
                        input_sample_r *= 0.5;
                        self.alp_u -= 1;
                        if self.alp_u < 0 || self.alp_u > self.delay_u {
                            self.alp_u = self.delay_u;
                        }
                        input_sample_l += self.a_ul[self.alp_u as usize];
                        input_sample_r += self.a_ur[self.alp_u as usize];
                        if damp > 6 {
                            avgtemp = input_sample_l;
                            input_sample_l += self.avg_ul;
                            input_sample_l *= 0.5;
                            self.avg_ul = avgtemp;
                            avgtemp = input_sample_r;
                            input_sample_r += self.avg_ur;
                            input_sample_r *= 0.5;
                            self.avg_ur = avgtemp;
                        }
                    }
                    active |= selector == 5;
                    if active {
                        allpasstemp = self.alp_v - 1;
                        if allpasstemp < 0 || allpasstemp > self.delay_v {
                            allpasstemp = self.delay_v;
                        }
                        input_sample_l -= self.a_vl[allpasstemp as usize] * 0.5;
                        self.a_vl[self.alp_v as usize] = input_sample_l;
                        input_sample_l *= 0.5;
                        input_sample_r -= self.a_vr[allpasstemp as usize] * 0.5;
                        self.a_vr[self.alp_v as usize] = input_sample_r;
                        input_sample_r *= 0.5;
                        self.alp_v -= 1;
                        if self.alp_v < 0 || self.alp_v > self.delay_v {
                            self.alp_v = self.delay_v;
                        }
                        input_sample_l += self.a_vl[self.alp_v as usize];
                        input_sample_r += self.a_vr[self.alp_v as usize];
                        if damp > 5 {
                            avgtemp = input_sample_l;
                            input_sample_l += self.avg_vl;
                            input_sample_l *= 0.5;
                            self.avg_vl = avgtemp;
                            avgtemp = input_sample_r;
                            input_sample_r += self.avg_vr;
                            input_sample_r *= 0.5;
                            self.avg_vr = avgtemp;
                        }
                    }
                    active |= selector == 4;
                    if active {
                        allpasstemp = self.alp_w - 1;
                        if allpasstemp < 0 || allpasstemp > self.delay_w {
                            allpasstemp = self.delay_w;
                        }
                        input_sample_l -= self.a_wl[allpasstemp as usize] * 0.5;
                        self.a_wl[self.alp_w as usize] = input_sample_l;
                        input_sample_l *= 0.5;
                        input_sample_r -= self.a_wr[allpasstemp as usize] * 0.5;
                        self.a_wr[self.alp_w as usize] = input_sample_r;
                        input_sample_r *= 0.5;
                        self.alp_w -= 1;
                        if self.alp_w < 0 || self.alp_w > self.delay_w {
                            self.alp_w = self.delay_w;
                        }
                        input_sample_l += self.a_wl[self.alp_w as usize];
                        input_sample_r += self.a_wr[self.alp_w as usize];
                        if damp > 4 {
                            avgtemp = input_sample_l;
                            input_sample_l += self.avg_wl;
                            input_sample_l *= 0.5;
                            self.avg_wl = avgtemp;
                            avgtemp = input_sample_r;
                            input_sample_r += self.avg_wr;
                            input_sample_r *= 0.5;
                            self.avg_wr = avgtemp;
                        }
                    }
                    active |= selector == 3;
                    if active {
                        allpasstemp = self.alp_x - 1;
                        if allpasstemp < 0 || allpasstemp > self.delay_x {
                            allpasstemp = self.delay_x;
                        }
                        input_sample_l -= self.a_xl[allpasstemp as usize] * 0.5;
                        self.a_xl[self.alp_x as usize] = input_sample_l;
                        input_sample_l *= 0.5;
                        input_sample_r -= self.a_xr[allpasstemp as usize] * 0.5;
                        self.a_xr[self.alp_x as usize] = input_sample_r;
                        input_sample_r *= 0.5;
                        self.alp_x -= 1;
                        if self.alp_x < 0 || self.alp_x > self.delay_x {
                            self.alp_x = self.delay_x;
                        }
                        input_sample_l += self.a_xl[self.alp_x as usize];
                        input_sample_r += self.a_xr[self.alp_x as usize];
                        if damp > 3 {
                            avgtemp = input_sample_l;
                            input_sample_l += self.avg_xl;
                            input_sample_l *= 0.5;
                            self.avg_xl = avgtemp;
                            avgtemp = input_sample_r;
                            input_sample_r += self.avg_xr;
                            input_sample_r *= 0.5;
                            self.avg_xr = avgtemp;
                        }
                    }
                    active |= selector == 2;
                    if active {
                        allpasstemp = self.alp_y - 1;
                        if allpasstemp < 0 || allpasstemp > self.delay_y {
                            allpasstemp = self.delay_y;
                        }
                        input_sample_l -= self.a_yl[allpasstemp as usize] * 0.5;
                        self.a_yl[self.alp_y as usize] = input_sample_l;
                        input_sample_l *= 0.5;
                        input_sample_r -= self.a_yr[allpasstemp as usize] * 0.5;
                        self.a_yr[self.alp_y as usize] = input_sample_r;
                        input_sample_r *= 0.5;
                        self.alp_y -= 1;
                        if self.alp_y < 0 || self.alp_y > self.delay_y {
                            self.alp_y = self.delay_y;
                        }
                        input_sample_l += self.a_yl[self.alp_y as usize];
                        input_sample_r += self.a_yr[self.alp_y as usize];
                        if damp > 2 {
                            avgtemp = input_sample_l;
                            input_sample_l += self.avg_yl;
                            input_sample_l *= 0.5;
                            self.avg_yl = avgtemp;
                            avgtemp = input_sample_r;
                            input_sample_r += self.avg_yr;
                            input_sample_r *= 0.5;
                            self.avg_yr = avgtemp;
                        }
                    }
                    active |= selector == 1;
                    if active {
                        allpasstemp = self.alp_z - 1;
                        if allpasstemp < 0 || allpasstemp > self.delay_z {
                            allpasstemp = self.delay_z;
                        }
                        input_sample_l -= self.a_zl[allpasstemp as usize] * 0.5;
                        self.a_zl[self.alp_z as usize] = input_sample_l;
                        input_sample_l *= 0.5;
                        input_sample_r -= self.a_zr[allpasstemp as usize] * 0.5;
                        self.a_zr[self.alp_z as usize] = input_sample_r;
                        input_sample_r *= 0.5;
                        self.alp_z -= 1;
                        if self.alp_z < 0 || self.alp_z > self.delay_z {
                            self.alp_z = self.delay_z;
                        }
                        input_sample_l += self.a_zl[self.alp_z as usize];
                        input_sample_r += self.a_zr[self.alp_z as usize];
                        if damp > 1 {
                            avgtemp = input_sample_l;
                            input_sample_l += self.avg_zl;
                            input_sample_l *= 0.5;
                            self.avg_zl = avgtemp;
                            avgtemp = input_sample_r;
                            input_sample_r += self.avg_zr;
                            input_sample_r *= 0.5;
                            self.avg_zr = avgtemp;
                        }
                    }
                }
                self.feedback_l = input_sample_l * feedbacklevel;
                self.feedback_r = input_sample_r * feedbacklevel;
                if gain != 1.0 {
                    input_sample_l *= gain;
                    input_sample_r *= gain;
                }
                input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                input_sample_l = f64::asin(input_sample_l);
                input_sample_r = f64::asin(input_sample_r);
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
