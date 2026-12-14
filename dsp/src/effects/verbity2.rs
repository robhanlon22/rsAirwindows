//! Verbity2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Verbity2",
    "rsvbt2",
    &[
        Parameter::new("RmSize", 0.5),
        Parameter::new("Sustain", 0.5),
        Parameter::new("Mulch", 0.5),
        Parameter::new("Wetness", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    iir_al: f64,
    iir_bl: f64,
    a_al: Box<[f64]>,
    a_fl: Box<[f64]>,
    a_kl: Box<[f64]>,
    a_pl: Box<[f64]>,
    a_ul: Box<[f64]>,
    a_bl: Box<[f64]>,
    a_gl: Box<[f64]>,
    a_ll: Box<[f64]>,
    a_ql: Box<[f64]>,
    a_vl: Box<[f64]>,
    a_cl: Box<[f64]>,
    a_hl: Box<[f64]>,
    a_ml: Box<[f64]>,
    a_rl: Box<[f64]>,
    a_wl: Box<[f64]>,
    a_dl: Box<[f64]>,
    a_il: Box<[f64]>,
    a_nl: Box<[f64]>,
    a_sl: Box<[f64]>,
    a_xl: Box<[f64]>,
    a_el: Box<[f64]>,
    a_jl: Box<[f64]>,
    a_ol: Box<[f64]>,
    a_tl: Box<[f64]>,
    a_yl: Box<[f64]>,
    feedback_al: f64,
    feedback_bl: f64,
    feedback_cl: f64,
    feedback_dl: f64,
    feedback_el: f64,
    previous_al: f64,
    previous_bl: f64,
    previous_cl: f64,
    previous_dl: f64,
    previous_el: f64,
    last_ref_l: [f64; 7],
    iir_ar: f64,
    iir_br: f64,
    a_ar: Box<[f64]>,
    a_fr: Box<[f64]>,
    a_kr: Box<[f64]>,
    a_pr: Box<[f64]>,
    a_ur: Box<[f64]>,
    a_br: Box<[f64]>,
    a_gr: Box<[f64]>,
    a_lr: Box<[f64]>,
    a_qr: Box<[f64]>,
    a_vr: Box<[f64]>,
    a_cr: Box<[f64]>,
    a_hr: Box<[f64]>,
    a_mr: Box<[f64]>,
    a_rr: Box<[f64]>,
    a_wr: Box<[f64]>,
    a_dr: Box<[f64]>,
    a_ir: Box<[f64]>,
    a_nr: Box<[f64]>,
    a_sr: Box<[f64]>,
    a_xr: Box<[f64]>,
    a_er: Box<[f64]>,
    a_jr: Box<[f64]>,
    a_or: Box<[f64]>,
    a_tr: Box<[f64]>,
    a_yr: Box<[f64]>,
    feedback_ar: f64,
    feedback_br: f64,
    feedback_cr: f64,
    feedback_dr: f64,
    feedback_er: f64,
    previous_ar: f64,
    previous_br: f64,
    previous_cr: f64,
    previous_dr: f64,
    previous_er: f64,
    last_ref_r: [f64; 7],
    count_a: i32,
    delay_a: i32,
    count_b: i32,
    delay_b: i32,
    count_c: i32,
    delay_c: i32,
    count_d: i32,
    delay_d: i32,
    count_e: i32,
    delay_e: i32,
    count_f: i32,
    delay_f: i32,
    count_g: i32,
    delay_g: i32,
    count_h: i32,
    delay_h: i32,
    count_i: i32,
    delay_i: i32,
    count_j: i32,
    delay_j: i32,
    count_k: i32,
    delay_k: i32,
    count_l: i32,
    delay_l: i32,
    count_m: i32,
    delay_m: i32,
    count_n: i32,
    delay_n: i32,
    count_o: i32,
    delay_o: i32,
    count_p: i32,
    delay_p: i32,
    count_q: i32,
    delay_q: i32,
    count_r: i32,
    delay_r: i32,
    count_s: i32,
    delay_s: i32,
    count_t: i32,
    delay_t: i32,
    count_u: i32,
    delay_u: i32,
    count_v: i32,
    delay_v: i32,
    count_w: i32,
    delay_w: i32,
    count_x: i32,
    delay_x: i32,
    count_y: i32,
    delay_y: i32,
    cycle: i32,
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
            a_al: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_al), 0.0, 5005),
            a_fl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_fl), 0.0, 4953),
            a_kl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_kl), 0.0, 4921),
            a_pl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_pl), 0.0, 4801),
            a_ul: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ul), 0.0, 4753),
            a_bl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_bl), 0.0, 4351),
            a_gl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_gl), 0.0, 4159),
            a_ll: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ll), 0.0, 3931),
            a_ql: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ql), 0.0, 3531),
            a_vl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_vl), 0.0, 3331),
            a_cl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_cl), 0.0, 3325),
            a_hl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_hl), 0.0, 2793),
            a_ml: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ml), 0.0, 2769),
            a_rl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_rl), 0.0, 2391),
            a_wl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_wl), 0.0, 2349),
            a_dl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_dl), 0.0, 2143),
            a_il: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_il), 0.0, 1813),
            a_nl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_nl), 0.0, 1735),
            a_sl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_sl), 0.0, 1173),
            a_xl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_xl), 0.0, 789),
            a_el: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_el), 0.0, 679),
            a_jl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_jl), 0.0, 645),
            a_ol: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ol), 0.0, 441),
            a_tl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_tl), 0.0, 351),
            a_yl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_yl), 0.0, 283),
            feedback_al: 0.0,
            feedback_bl: 0.0,
            feedback_cl: 0.0,
            feedback_dl: 0.0,
            feedback_el: 0.0,
            previous_al: 0.0,
            previous_bl: 0.0,
            previous_cl: 0.0,
            previous_dl: 0.0,
            previous_el: 0.0,
            last_ref_l: [0.0; 7],
            iir_ar: 0.0,
            iir_br: 0.0,
            a_ar: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ar), 0.0, 5005),
            a_fr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_fr), 0.0, 4953),
            a_kr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_kr), 0.0, 4921),
            a_pr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_pr), 0.0, 4801),
            a_ur: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ur), 0.0, 4753),
            a_br: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_br), 0.0, 4351),
            a_gr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_gr), 0.0, 4159),
            a_lr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_lr), 0.0, 3931),
            a_qr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_qr), 0.0, 3531),
            a_vr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_vr), 0.0, 3331),
            a_cr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_cr), 0.0, 3325),
            a_hr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_hr), 0.0, 2793),
            a_mr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_mr), 0.0, 2769),
            a_rr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_rr), 0.0, 2391),
            a_wr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_wr), 0.0, 2349),
            a_dr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_dr), 0.0, 2143),
            a_ir: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ir), 0.0, 1813),
            a_nr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_nr), 0.0, 1735),
            a_sr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_sr), 0.0, 1173),
            a_xr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_xr), 0.0, 789),
            a_er: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_er), 0.0, 679),
            a_jr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_jr), 0.0, 645),
            a_or: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_or), 0.0, 441),
            a_tr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_tr), 0.0, 351),
            a_yr: crate::buffer(old.map(|s| &mut s.a_yr), 0.0, 283),
            feedback_ar: 0.0,
            feedback_br: 0.0,
            feedback_cr: 0.0,
            feedback_dr: 0.0,
            feedback_er: 0.0,
            previous_ar: 0.0,
            previous_br: 0.0,
            previous_cr: 0.0,
            previous_dr: 0.0,
            previous_er: 0.0,
            last_ref_r: [0.0; 7],
            count_a: 1,
            delay_a: 0,
            count_b: 1,
            delay_b: 0,
            count_c: 1,
            delay_c: 0,
            count_d: 1,
            delay_d: 0,
            count_e: 1,
            delay_e: 0,
            count_f: 1,
            delay_f: 0,
            count_g: 1,
            delay_g: 0,
            count_h: 1,
            delay_h: 0,
            count_i: 1,
            delay_i: 0,
            count_j: 1,
            delay_j: 0,
            count_k: 1,
            delay_k: 0,
            count_l: 1,
            delay_l: 0,
            count_m: 1,
            delay_m: 0,
            count_n: 1,
            delay_n: 0,
            count_o: 1,
            delay_o: 0,
            count_p: 1,
            delay_p: 0,
            count_q: 1,
            delay_q: 0,
            count_r: 1,
            delay_r: 0,
            count_s: 1,
            delay_s: 0,
            count_t: 1,
            delay_t: 0,
            count_u: 1,
            delay_u: 0,
            count_v: 1,
            delay_v: 0,
            count_w: 1,
            delay_w: 0,
            count_x: 1,
            delay_x: 0,
            count_y: 1,
            delay_y: 0,
            cycle: 0,
            noise: crate::noise::Stereo::default(),
        }
    }
}
// The folded return x * (1 - |x|) begins amplifying its input beyond
// |x| = 2. Bound it there to avoid quadratic growth around the loop.
fn damped_feedback(sample: f64, regen: f64) -> f64 {
    (sample * (regen * (1.0 - (sample * regen).abs()))).clamp(-2.0, 2.0)
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_rm_size, control_sustain, control_mulch, control_wetness] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut cycle_end: i32 = f64::floor(overallscale) as i32;
        cycle_end = cycle_end.clamp(1, 4);
        if self.cycle > cycle_end - 1 {
            self.cycle = cycle_end - 1;
        }
        let size = f64::powf(f64::from(control_rm_size), 2.0) * 0.9 + 0.1;
        let regen: f64 = (1.0 - f64::powf(1.0 - f64::from(control_sustain), 3.0)) * 0.00032;
        let mulch_setting = f64::from(control_mulch);
        let lowpass: f64 = (1.0 - mulch_setting * 0.75) / f64::sqrt(overallscale);
        let highpass: f64 = (0.007 + mulch_setting * 0.022) / f64::sqrt(overallscale);
        let interpolate_max: f64 = 0.07 + mulch_setting * 0.4;
        let mut wet = f64::from(control_wetness) * 2.0;
        let mut dry: f64 = 2.0 - wet;
        wet = wet.clamp(0.0, 1.0);
        dry = dry.clamp(0.0, 1.0);
        self.delay_a = (5003.0 * size) as i32;
        self.delay_f = (4951.0 * size) as i32;
        self.delay_k = (4919.0 * size) as i32;
        self.delay_p = (4799.0 * size) as i32;
        self.delay_u = (4751.0 * size) as i32;
        self.delay_b = (4349.0 * size) as i32;
        self.delay_g = (4157.0 * size) as i32;
        self.delay_l = (3929.0 * size) as i32;
        self.delay_q = (3529.0 * size) as i32;
        self.delay_v = (3329.0 * size) as i32;
        self.delay_c = (3323.0 * size) as i32;
        self.delay_h = (2791.0 * size) as i32;
        self.delay_m = (2767.0 * size) as i32;
        self.delay_r = (2389.0 * size) as i32;
        self.delay_w = (2347.0 * size) as i32;
        self.delay_d = (2141.0 * size) as i32;
        self.delay_i = (1811.0 * size) as i32;
        self.delay_n = (1733.0 * size) as i32;
        self.delay_s = (1171.0 * size) as i32;
        self.delay_x = (787.0 * size) as i32;
        self.delay_e = (677.0 * size) as i32;
        self.delay_j = (643.0 * size) as i32;
        self.delay_o = (439.0 * size) as i32;
        self.delay_t = (349.0 * size) as i32;
        self.delay_y = (281.0 * size) as i32;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut dry_sample_l: f64 = input_sample_l;
            let mut dry_sample_r: f64 = input_sample_r;
            if f64::abs(self.iir_al) < 1.18e-37 {
                self.iir_al = 0.0;
            }
            self.iir_al = self.iir_al * (1.0 - highpass) + input_sample_l * highpass;
            input_sample_l -= self.iir_al;
            if f64::abs(self.iir_ar) < 1.18e-37 {
                self.iir_ar = 0.0;
            }
            self.iir_ar = self.iir_ar * (1.0 - highpass) + input_sample_r * highpass;
            input_sample_r -= self.iir_ar;
            let interpolate_l: f64 = interpolate_max
                + interpolate_max * (f64::from(self.noise.left) / crate::noise::UINT_MAX);
            let interpolate_r: f64 = interpolate_max
                + interpolate_max * (f64::from(self.noise.right) / crate::noise::UINT_MAX);
            self.cycle += 1;
            if self.cycle == cycle_end {
                self.feedback_al =
                    self.feedback_al * (1.0 - interpolate_l) + self.previous_al * interpolate_l;
                self.previous_al = self.feedback_al;
                self.feedback_bl =
                    self.feedback_bl * (1.0 - interpolate_l) + self.previous_bl * interpolate_l;
                self.previous_bl = self.feedback_bl;
                self.feedback_cl =
                    self.feedback_cl * (1.0 - interpolate_l) + self.previous_cl * interpolate_l;
                self.previous_cl = self.feedback_cl;
                self.feedback_dl =
                    self.feedback_dl * (1.0 - interpolate_l) + self.previous_dl * interpolate_l;
                self.previous_dl = self.feedback_dl;
                self.feedback_el =
                    self.feedback_el * (1.0 - interpolate_l) + self.previous_el * interpolate_l;
                self.previous_el = self.feedback_el;
                self.feedback_ar =
                    self.feedback_ar * (1.0 - interpolate_r) + self.previous_ar * interpolate_r;
                self.previous_ar = self.feedback_ar;
                self.feedback_br =
                    self.feedback_br * (1.0 - interpolate_r) + self.previous_br * interpolate_r;
                self.previous_br = self.feedback_br;
                self.feedback_cr =
                    self.feedback_cr * (1.0 - interpolate_r) + self.previous_cr * interpolate_r;
                self.previous_cr = self.feedback_cr;
                self.feedback_dr =
                    self.feedback_dr * (1.0 - interpolate_r) + self.previous_dr * interpolate_r;
                self.previous_dr = self.feedback_dr;
                self.feedback_er =
                    self.feedback_er * (1.0 - interpolate_r) + self.previous_er * interpolate_r;
                self.previous_er = self.feedback_er;
                self.a_al[self.count_a as usize] =
                    input_sample_l + damped_feedback(self.feedback_al, regen);
                self.a_bl[self.count_b as usize] =
                    input_sample_l + damped_feedback(self.feedback_bl, regen);
                self.a_cl[self.count_c as usize] =
                    input_sample_l + damped_feedback(self.feedback_cl, regen);
                self.a_dl[self.count_d as usize] =
                    input_sample_l + damped_feedback(self.feedback_dl, regen);
                self.a_el[self.count_e as usize] =
                    input_sample_l + damped_feedback(self.feedback_el, regen);
                self.a_ar[self.count_a as usize] =
                    input_sample_r + damped_feedback(self.feedback_ar, regen);
                self.a_br[self.count_b as usize] =
                    input_sample_r + damped_feedback(self.feedback_br, regen);
                self.a_cr[self.count_c as usize] =
                    input_sample_r + damped_feedback(self.feedback_cr, regen);
                self.a_dr[self.count_d as usize] =
                    input_sample_r + damped_feedback(self.feedback_dr, regen);
                self.a_er[self.count_e as usize] =
                    input_sample_r + damped_feedback(self.feedback_er, regen);
                self.count_a += 1;
                if self.count_a < 0 || self.count_a > self.delay_a {
                    self.count_a = 0;
                }
                self.count_b += 1;
                if self.count_b < 0 || self.count_b > self.delay_b {
                    self.count_b = 0;
                }
                self.count_c += 1;
                if self.count_c < 0 || self.count_c > self.delay_c {
                    self.count_c = 0;
                }
                self.count_d += 1;
                if self.count_d < 0 || self.count_d > self.delay_d {
                    self.count_d = 0;
                }
                self.count_e += 1;
                if self.count_e < 0 || self.count_e > self.delay_e {
                    self.count_e = 0;
                }
                let out_al: f64 = self.a_al[(self.count_a
                    - (if self.count_a > self.delay_a {
                        self.delay_a + 1
                    } else {
                        0
                    })) as usize];
                let out_bl: f64 = self.a_bl[(self.count_b
                    - (if self.count_b > self.delay_b {
                        self.delay_b + 1
                    } else {
                        0
                    })) as usize];
                let out_cl: f64 = self.a_cl[(self.count_c
                    - (if self.count_c > self.delay_c {
                        self.delay_c + 1
                    } else {
                        0
                    })) as usize];
                let out_dl: f64 = self.a_dl[(self.count_d
                    - (if self.count_d > self.delay_d {
                        self.delay_d + 1
                    } else {
                        0
                    })) as usize];
                let out_el: f64 = self.a_el[(self.count_e
                    - (if self.count_e > self.delay_e {
                        self.delay_e + 1
                    } else {
                        0
                    })) as usize];
                let out_ar: f64 = self.a_ar[(self.count_a
                    - (if self.count_a > self.delay_a {
                        self.delay_a + 1
                    } else {
                        0
                    })) as usize];
                let out_br: f64 = self.a_br[(self.count_b
                    - (if self.count_b > self.delay_b {
                        self.delay_b + 1
                    } else {
                        0
                    })) as usize];
                let out_cr: f64 = self.a_cr[(self.count_c
                    - (if self.count_c > self.delay_c {
                        self.delay_c + 1
                    } else {
                        0
                    })) as usize];
                let out_dr: f64 = self.a_dr[(self.count_d
                    - (if self.count_d > self.delay_d {
                        self.delay_d + 1
                    } else {
                        0
                    })) as usize];
                let out_er: f64 = self.a_er[(self.count_e
                    - (if self.count_e > self.delay_e {
                        self.delay_e + 1
                    } else {
                        0
                    })) as usize];
                self.a_fl[self.count_f as usize] =
                    out_al * 3.0 - (out_bl + out_cl + out_dl + out_el) * 2.0;
                self.a_gl[self.count_g as usize] =
                    out_bl * 3.0 - (out_al + out_cl + out_dl + out_el) * 2.0;
                self.a_hl[self.count_h as usize] =
                    out_cl * 3.0 - (out_al + out_bl + out_dl + out_el) * 2.0;
                self.a_il[self.count_i as usize] =
                    out_dl * 3.0 - (out_al + out_bl + out_cl + out_el) * 2.0;
                self.a_jl[self.count_j as usize] =
                    out_el * 3.0 - (out_al + out_bl + out_cl + out_dl) * 2.0;
                self.a_fr[self.count_f as usize] =
                    out_ar * 3.0 - (out_br + out_cr + out_dr + out_er) * 2.0;
                self.a_gr[self.count_g as usize] =
                    out_br * 3.0 - (out_ar + out_cr + out_dr + out_er) * 2.0;
                self.a_hr[self.count_h as usize] =
                    out_cr * 3.0 - (out_ar + out_br + out_dr + out_er) * 2.0;
                self.a_ir[self.count_i as usize] =
                    out_dr * 3.0 - (out_ar + out_br + out_cr + out_er) * 2.0;
                self.a_jr[self.count_j as usize] =
                    out_er * 3.0 - (out_ar + out_br + out_cr + out_dr) * 2.0;
                self.count_f += 1;
                if self.count_f < 0 || self.count_f > self.delay_f {
                    self.count_f = 0;
                }
                self.count_g += 1;
                if self.count_g < 0 || self.count_g > self.delay_g {
                    self.count_g = 0;
                }
                self.count_h += 1;
                if self.count_h < 0 || self.count_h > self.delay_h {
                    self.count_h = 0;
                }
                self.count_i += 1;
                if self.count_i < 0 || self.count_i > self.delay_i {
                    self.count_i = 0;
                }
                self.count_j += 1;
                if self.count_j < 0 || self.count_j > self.delay_j {
                    self.count_j = 0;
                }
                let out_fl: f64 = self.a_fl[(self.count_f
                    - (if self.count_f > self.delay_f {
                        self.delay_f + 1
                    } else {
                        0
                    })) as usize];
                let out_gl: f64 = self.a_gl[(self.count_g
                    - (if self.count_g > self.delay_g {
                        self.delay_g + 1
                    } else {
                        0
                    })) as usize];
                let out_hl: f64 = self.a_hl[(self.count_h
                    - (if self.count_h > self.delay_h {
                        self.delay_h + 1
                    } else {
                        0
                    })) as usize];
                let out_il: f64 = self.a_il[(self.count_i
                    - (if self.count_i > self.delay_i {
                        self.delay_i + 1
                    } else {
                        0
                    })) as usize];
                let out_jl: f64 = self.a_jl[(self.count_j
                    - (if self.count_j > self.delay_j {
                        self.delay_j + 1
                    } else {
                        0
                    })) as usize];
                let out_fr: f64 = self.a_fr[(self.count_f
                    - (if self.count_f > self.delay_f {
                        self.delay_f + 1
                    } else {
                        0
                    })) as usize];
                let out_gr: f64 = self.a_gr[(self.count_g
                    - (if self.count_g > self.delay_g {
                        self.delay_g + 1
                    } else {
                        0
                    })) as usize];
                let out_hr: f64 = self.a_hr[(self.count_h
                    - (if self.count_h > self.delay_h {
                        self.delay_h + 1
                    } else {
                        0
                    })) as usize];
                let out_ir: f64 = self.a_ir[(self.count_i
                    - (if self.count_i > self.delay_i {
                        self.delay_i + 1
                    } else {
                        0
                    })) as usize];
                let out_jr: f64 = self.a_jr[(self.count_j
                    - (if self.count_j > self.delay_j {
                        self.delay_j + 1
                    } else {
                        0
                    })) as usize];
                self.a_kl[self.count_k as usize] =
                    out_fl * 3.0 - (out_gl + out_hl + out_il + out_jl) * 2.0;
                self.a_ll[self.count_l as usize] =
                    out_gl * 3.0 - (out_fl + out_hl + out_il + out_jl) * 2.0;
                self.a_ml[self.count_m as usize] =
                    out_hl * 3.0 - (out_fl + out_gl + out_il + out_jl) * 2.0;
                self.a_nl[self.count_n as usize] =
                    out_il * 3.0 - (out_fl + out_gl + out_hl + out_jl) * 2.0;
                self.a_ol[self.count_o as usize] =
                    out_jl * 3.0 - (out_fl + out_gl + out_hl + out_il) * 2.0;
                self.a_kr[self.count_k as usize] =
                    out_fr * 3.0 - (out_gr + out_hr + out_ir + out_jr) * 2.0;
                self.a_lr[self.count_l as usize] =
                    out_gr * 3.0 - (out_fr + out_hr + out_ir + out_jr) * 2.0;
                self.a_mr[self.count_m as usize] =
                    out_hr * 3.0 - (out_fr + out_gr + out_ir + out_jr) * 2.0;
                self.a_nr[self.count_n as usize] =
                    out_ir * 3.0 - (out_fr + out_gr + out_hr + out_jr) * 2.0;
                self.a_or[self.count_o as usize] =
                    out_jr * 3.0 - (out_fr + out_gr + out_hr + out_ir) * 2.0;
                self.count_k += 1;
                if self.count_k < 0 || self.count_k > self.delay_k {
                    self.count_k = 0;
                }
                self.count_l += 1;
                if self.count_l < 0 || self.count_l > self.delay_l {
                    self.count_l = 0;
                }
                self.count_m += 1;
                if self.count_m < 0 || self.count_m > self.delay_m {
                    self.count_m = 0;
                }
                self.count_n += 1;
                if self.count_n < 0 || self.count_n > self.delay_n {
                    self.count_n = 0;
                }
                self.count_o += 1;
                if self.count_o < 0 || self.count_o > self.delay_o {
                    self.count_o = 0;
                }
                let out_kl: f64 = self.a_kl[(self.count_k
                    - (if self.count_k > self.delay_k {
                        self.delay_k + 1
                    } else {
                        0
                    })) as usize];
                let out_ll: f64 = self.a_ll[(self.count_l
                    - (if self.count_l > self.delay_l {
                        self.delay_l + 1
                    } else {
                        0
                    })) as usize];
                let out_ml: f64 = self.a_ml[(self.count_m
                    - (if self.count_m > self.delay_m {
                        self.delay_m + 1
                    } else {
                        0
                    })) as usize];
                let out_nl: f64 = self.a_nl[(self.count_n
                    - (if self.count_n > self.delay_n {
                        self.delay_n + 1
                    } else {
                        0
                    })) as usize];
                let out_ol: f64 = self.a_ol[(self.count_o
                    - (if self.count_o > self.delay_o {
                        self.delay_o + 1
                    } else {
                        0
                    })) as usize];
                let out_kr: f64 = self.a_kr[(self.count_k
                    - (if self.count_k > self.delay_k {
                        self.delay_k + 1
                    } else {
                        0
                    })) as usize];
                let out_lr: f64 = self.a_lr[(self.count_l
                    - (if self.count_l > self.delay_l {
                        self.delay_l + 1
                    } else {
                        0
                    })) as usize];
                let out_mr: f64 = self.a_mr[(self.count_m
                    - (if self.count_m > self.delay_m {
                        self.delay_m + 1
                    } else {
                        0
                    })) as usize];
                let out_nr: f64 = self.a_nr[(self.count_n
                    - (if self.count_n > self.delay_n {
                        self.delay_n + 1
                    } else {
                        0
                    })) as usize];
                let out_or: f64 = self.a_or[(self.count_o
                    - (if self.count_o > self.delay_o {
                        self.delay_o + 1
                    } else {
                        0
                    })) as usize];
                self.a_pl[self.count_p as usize] =
                    out_kl * 3.0 - (out_ll + out_ml + out_nl + out_ol) * 2.0;
                self.a_ql[self.count_q as usize] =
                    out_ll * 3.0 - (out_kl + out_ml + out_nl + out_ol) * 2.0;
                self.a_rl[self.count_r as usize] =
                    out_ml * 3.0 - (out_kl + out_ll + out_nl + out_ol) * 2.0;
                self.a_sl[self.count_s as usize] =
                    out_nl * 3.0 - (out_kl + out_ll + out_ml + out_ol) * 2.0;
                self.a_tl[self.count_t as usize] =
                    out_ol * 3.0 - (out_kl + out_ll + out_ml + out_nl) * 2.0;
                self.a_pr[self.count_p as usize] =
                    out_kr * 3.0 - (out_lr + out_mr + out_nr + out_or) * 2.0;
                self.a_qr[self.count_q as usize] =
                    out_lr * 3.0 - (out_kr + out_mr + out_nr + out_or) * 2.0;
                self.a_rr[self.count_r as usize] =
                    out_mr * 3.0 - (out_kr + out_lr + out_nr + out_or) * 2.0;
                self.a_sr[self.count_s as usize] =
                    out_nr * 3.0 - (out_kr + out_lr + out_mr + out_or) * 2.0;
                self.a_tr[self.count_t as usize] =
                    out_or * 3.0 - (out_kr + out_lr + out_mr + out_nr) * 2.0;
                self.count_p += 1;
                if self.count_p < 0 || self.count_p > self.delay_p {
                    self.count_p = 0;
                }
                self.count_q += 1;
                if self.count_q < 0 || self.count_q > self.delay_q {
                    self.count_q = 0;
                }
                self.count_r += 1;
                if self.count_r < 0 || self.count_r > self.delay_r {
                    self.count_r = 0;
                }
                self.count_s += 1;
                if self.count_s < 0 || self.count_s > self.delay_s {
                    self.count_s = 0;
                }
                self.count_t += 1;
                if self.count_t < 0 || self.count_t > self.delay_t {
                    self.count_t = 0;
                }
                let out_pl: f64 = self.a_pl[(self.count_p
                    - (if self.count_p > self.delay_p {
                        self.delay_p + 1
                    } else {
                        0
                    })) as usize];
                let out_ql: f64 = self.a_ql[(self.count_q
                    - (if self.count_q > self.delay_q {
                        self.delay_q + 1
                    } else {
                        0
                    })) as usize];
                let out_rl: f64 = self.a_rl[(self.count_r
                    - (if self.count_r > self.delay_r {
                        self.delay_r + 1
                    } else {
                        0
                    })) as usize];
                let out_sl: f64 = self.a_sl[(self.count_s
                    - (if self.count_s > self.delay_s {
                        self.delay_s + 1
                    } else {
                        0
                    })) as usize];
                let out_tl: f64 = self.a_tl[(self.count_t
                    - (if self.count_t > self.delay_t {
                        self.delay_t + 1
                    } else {
                        0
                    })) as usize];
                let out_pr: f64 = self.a_pr[(self.count_p
                    - (if self.count_p > self.delay_p {
                        self.delay_p + 1
                    } else {
                        0
                    })) as usize];
                let out_qr: f64 = self.a_qr[(self.count_q
                    - (if self.count_q > self.delay_q {
                        self.delay_q + 1
                    } else {
                        0
                    })) as usize];
                let out_rr: f64 = self.a_rr[(self.count_r
                    - (if self.count_r > self.delay_r {
                        self.delay_r + 1
                    } else {
                        0
                    })) as usize];
                let out_sr: f64 = self.a_sr[(self.count_s
                    - (if self.count_s > self.delay_s {
                        self.delay_s + 1
                    } else {
                        0
                    })) as usize];
                let out_tr: f64 = self.a_tr[(self.count_t
                    - (if self.count_t > self.delay_t {
                        self.delay_t + 1
                    } else {
                        0
                    })) as usize];
                self.a_ul[self.count_u as usize] =
                    out_pl * 3.0 - (out_ql + out_rl + out_sl + out_tl) * 2.0;
                self.a_vl[self.count_v as usize] =
                    out_ql * 3.0 - (out_pl + out_rl + out_sl + out_tl) * 2.0;
                self.a_wl[self.count_w as usize] =
                    out_rl * 3.0 - (out_pl + out_ql + out_sl + out_tl) * 2.0;
                self.a_xl[self.count_x as usize] =
                    out_sl * 3.0 - (out_pl + out_ql + out_rl + out_tl) * 2.0;
                self.a_yl[self.count_y as usize] =
                    out_tl * 3.0 - (out_pl + out_ql + out_rl + out_sl) * 2.0;
                self.a_ur[self.count_u as usize] =
                    out_pr * 3.0 - (out_qr + out_rr + out_sr + out_tr) * 2.0;
                self.a_vr[self.count_v as usize] =
                    out_qr * 3.0 - (out_pr + out_rr + out_sr + out_tr) * 2.0;
                self.a_wr[self.count_w as usize] =
                    out_rr * 3.0 - (out_pr + out_qr + out_sr + out_tr) * 2.0;
                self.a_xr[self.count_x as usize] =
                    out_sr * 3.0 - (out_pr + out_qr + out_rr + out_tr) * 2.0;
                self.a_yr[self.count_y as usize] =
                    out_tr * 3.0 - (out_pr + out_qr + out_rr + out_sr) * 2.0;
                self.count_u += 1;
                if self.count_u < 0 || self.count_u > self.delay_u {
                    self.count_u = 0;
                }
                self.count_v += 1;
                if self.count_v < 0 || self.count_v > self.delay_v {
                    self.count_v = 0;
                }
                self.count_w += 1;
                if self.count_w < 0 || self.count_w > self.delay_w {
                    self.count_w = 0;
                }
                self.count_x += 1;
                if self.count_x < 0 || self.count_x > self.delay_x {
                    self.count_x = 0;
                }
                self.count_y += 1;
                if self.count_y < 0 || self.count_y > self.delay_y {
                    self.count_y = 0;
                }
                let out_ul: f64 = self.a_ul[(self.count_u
                    - (if self.count_u > self.delay_u {
                        self.delay_u + 1
                    } else {
                        0
                    })) as usize];
                let out_vl: f64 = self.a_vl[(self.count_v
                    - (if self.count_v > self.delay_v {
                        self.delay_v + 1
                    } else {
                        0
                    })) as usize];
                let out_wl: f64 = self.a_wl[(self.count_w
                    - (if self.count_w > self.delay_w {
                        self.delay_w + 1
                    } else {
                        0
                    })) as usize];
                let out_xl: f64 = self.a_xl[(self.count_x
                    - (if self.count_x > self.delay_x {
                        self.delay_x + 1
                    } else {
                        0
                    })) as usize];
                let out_yl: f64 = self.a_yl[(self.count_y
                    - (if self.count_y > self.delay_y {
                        self.delay_y + 1
                    } else {
                        0
                    })) as usize];
                let out_ur: f64 = self.a_ur[(self.count_u
                    - (if self.count_u > self.delay_u {
                        self.delay_u + 1
                    } else {
                        0
                    })) as usize];
                let out_vr: f64 = self.a_vr[(self.count_v
                    - (if self.count_v > self.delay_v {
                        self.delay_v + 1
                    } else {
                        0
                    })) as usize];
                let out_wr: f64 = self.a_wr[(self.count_w
                    - (if self.count_w > self.delay_w {
                        self.delay_w + 1
                    } else {
                        0
                    })) as usize];
                let out_xr: f64 = self.a_xr[(self.count_x
                    - (if self.count_x > self.delay_x {
                        self.delay_x + 1
                    } else {
                        0
                    })) as usize];
                let out_yr: f64 = self.a_yr[(self.count_y
                    - (if self.count_y > self.delay_y {
                        self.delay_y + 1
                    } else {
                        0
                    })) as usize];
                self.feedback_ar = out_ul * 3.0 - (out_vl + out_wl + out_xl + out_yl) * 2.0;
                self.feedback_bl = out_vl * 3.0 - (out_ul + out_wl + out_xl + out_yl) * 2.0;
                self.feedback_cr = out_wl * 3.0 - (out_ul + out_vl + out_xl + out_yl) * 2.0;
                self.feedback_dl = out_xl * 3.0 - (out_ul + out_vl + out_wl + out_yl) * 2.0;
                self.feedback_er = out_yl * 3.0 - (out_ul + out_vl + out_wl + out_xl) * 2.0;
                self.feedback_al = out_ur * 3.0 - (out_vr + out_wr + out_xr + out_yr) * 2.0;
                self.feedback_br = out_vr * 3.0 - (out_ur + out_wr + out_xr + out_yr) * 2.0;
                self.feedback_cl = out_wr * 3.0 - (out_ur + out_vr + out_xr + out_yr) * 2.0;
                self.feedback_dr = out_xr * 3.0 - (out_ur + out_vr + out_wr + out_yr) * 2.0;
                self.feedback_el = out_yr * 3.0 - (out_ur + out_vr + out_wr + out_xr) * 2.0;
                input_sample_l = (out_ul + out_vl + out_wl + out_xl + out_yl) * 0.0016;
                input_sample_r = (out_ur + out_vr + out_wr + out_xr + out_yr) * 0.0016;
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
            if f64::abs(self.iir_bl) < 1.18e-37 {
                self.iir_bl = 0.0;
            }
            self.iir_bl = self.iir_bl * (1.0 - lowpass) + input_sample_l * lowpass;
            input_sample_l = self.iir_bl;
            if f64::abs(self.iir_br) < 1.18e-37 {
                self.iir_br = 0.0;
            }
            self.iir_br = self.iir_br * (1.0 - lowpass) + input_sample_r * lowpass;
            input_sample_r = self.iir_br;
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
