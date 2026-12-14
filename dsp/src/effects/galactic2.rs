//! Galactic2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Galactic2",
    "rsgalb",
    &[
        Parameter::new("Drive", 0.5),
        Parameter::new("Sustain", 0.5),
        Parameter::new("Darken", 0.5),
        Parameter::new("Wetness", 1.0),
    ],
);

const SHORT_A: i32 = 683;
const SHORT_B: i32 = 2339;
const SHORT_C: i32 = 2381;
const SHORT_D: i32 = 887;
const SHORT_E: i32 = 743;
const SHORT_F: i32 = 1823;
const SHORT_G: i32 = 1151;
const SHORT_H: i32 = 2833;
const SHORT_I: i32 = 521;
const SHORT_J: i32 = 3331;
const SHORT_K: i32 = 2851;
const SHORT_L: i32 = 1747;
const SHORT_M: i32 = 3389;
const SHORT_N: i32 = 83;
const SHORT_O: i32 = 443;
const SHORT_P: i32 = 3221;
#[derive(Debug)]
struct State {
    feedback_a: f64,
    feedback_b: f64,
    feedback_c: f64,
    feedback_d: f64,
    iir_a: f64,
    iir_b: f64,
    iir_c: f64,
    iir_d: f64,
    iir_e: f64,
    iir_f: f64,
    iir_g: f64,
    iir_h: f64,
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
    a_nl: [f64; 88],
    a_ol: Box<[f64]>,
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
    a_mr: Box<[f64]>,
    a_nr: [f64; 88],
    a_or: Box<[f64]>,
    a_pr: Box<[f64]>,
    feedback_al: f64,
    feedback_bl: f64,
    feedback_cl: f64,
    feedback_dl: f64,
    feedback_dr: f64,
    feedback_hr: f64,
    feedback_lr: f64,
    feedback_pr: f64,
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
    prev_out_dl: f64,
    prev_out_dr: f64,
    prev_out_el: f64,
    prev_out_er: f64,
    final_out_al: f64,
    final_out_ar: f64,
    final_out_bl: f64,
    final_out_br: f64,
    final_out_cl: f64,
    final_out_cr: f64,
    final_out_dl: f64,
    final_out_dr: f64,
    final_out_el: f64,
    final_out_er: f64,
    prev_in_al: f64,
    prev_in_ar: f64,
    prev_in_bl: f64,
    prev_in_br: f64,
    prev_in_cl: f64,
    prev_in_cr: f64,
    prev_in_dl: f64,
    prev_in_dr: f64,
    prev_in_el: f64,
    prev_in_er: f64,
    in_trim_a: f64,
    in_trim_b: f64,
    wet_a: f64,
    wet_b: f64,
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
            feedback_a: 1.0,
            feedback_b: 1.0,
            feedback_c: 1.0,
            feedback_d: 1.0,
            iir_a: 0.0,
            iir_b: 0.0,
            iir_c: 0.0,
            iir_d: 0.0,
            iir_e: 0.0,
            iir_f: 0.0,
            iir_g: 0.0,
            iir_h: 0.0,
            a_al: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_al), 0.0, 688),
            a_bl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_bl), 0.0, 2344),
            a_cl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_cl), 0.0, 2386),
            a_dl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_dl), 0.0, 892),
            a_el: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_el), 0.0, 748),
            a_fl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_fl), 0.0, 1828),
            a_gl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_gl), 0.0, 1156),
            a_hl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_hl), 0.0, 2838),
            a_il: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_il), 0.0, 526),
            a_jl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_jl), 0.0, 3336),
            a_kl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_kl), 0.0, 2856),
            a_ll: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ll), 0.0, 1752),
            a_ml: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ml), 0.0, 3394),
            a_nl: [0.0; 88],
            a_ol: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ol), 0.0, 448),
            a_pl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_pl), 0.0, 3226),
            a_ar: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ar), 0.0, 688),
            a_br: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_br), 0.0, 2344),
            a_cr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_cr), 0.0, 2386),
            a_dr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_dr), 0.0, 892),
            a_er: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_er), 0.0, 748),
            a_fr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_fr), 0.0, 1828),
            a_gr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_gr), 0.0, 1156),
            a_hr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_hr), 0.0, 2838),
            a_ir: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ir), 0.0, 526),
            a_jr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_jr), 0.0, 3336),
            a_kr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_kr), 0.0, 2856),
            a_lr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_lr), 0.0, 1752),
            a_mr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_mr), 0.0, 3394),
            a_nr: [0.0; 88],
            a_or: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_or), 0.0, 448),
            a_pr: crate::buffer(old.map(|s| &mut s.a_pr), 0.0, 3226),
            feedback_al: 0.0,
            feedback_bl: 0.0,
            feedback_cl: 0.0,
            feedback_dl: 0.0,
            feedback_dr: 0.0,
            feedback_hr: 0.0,
            feedback_lr: 0.0,
            feedback_pr: 0.0,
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
            prev_out_dl: 0.0,
            prev_out_dr: 0.0,
            prev_out_el: 0.0,
            prev_out_er: 0.0,
            final_out_al: 0.0,
            final_out_ar: 0.0,
            final_out_bl: 0.0,
            final_out_br: 0.0,
            final_out_cl: 0.0,
            final_out_cr: 0.0,
            final_out_dl: 0.0,
            final_out_dr: 0.0,
            final_out_el: 0.0,
            final_out_er: 0.0,
            prev_in_al: 0.0,
            prev_in_ar: 0.0,
            prev_in_bl: 0.0,
            prev_in_br: 0.0,
            prev_in_cl: 0.0,
            prev_in_cr: 0.0,
            prev_in_dl: 0.0,
            prev_in_dr: 0.0,
            prev_in_el: 0.0,
            prev_in_er: 0.0,
            in_trim_a: 1.0,
            in_trim_b: 1.0,
            wet_a: 0.25,
            wet_b: 0.25,
            noise: crate::noise::Stereo::default(),
        }
    }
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
        let &[control_drive, control_sustain, control_darken, control_wetness] = params;
        let mut sample_frames = left.len() as i32;
        let in_frames_to_process: i32 = sample_frames;
        let overallscale = crate::math::scale(sample_rate);
        let mut cycle_end: i32 = f64::floor(overallscale) as i32;
        cycle_end = cycle_end.clamp(1, 4);
        if self.cycle > cycle_end - 1 {
            self.cycle = cycle_end - 1;
        }
        self.in_trim_a = self.in_trim_b;
        self.in_trim_b = f64::powf(f64::from(control_drive), 4.0);
        let mut regen: f64 = 1.0 - f64::powf(1.0 - f64::from(control_sustain), 4.0);
        regen *= 0.063;
        let stages = f64::from(control_darken);
        self.wet_a = self.wet_b;
        self.wet_b = 1.0 - f64::powf(1.0 - f64::from(control_wetness), 4.0);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            sample_frames -= 1;
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            let temp: f64 = f64::from(sample_frames) / f64::from(in_frames_to_process);
            let input_gain: f64 = self.in_trim_a * temp + self.in_trim_b * (1.0 - temp);
            let wet: f64 = self.wet_a * temp + self.wet_b * (1.0 - temp);
            let mut out_sample: f64;
            self.cycle += 1;
            if self.cycle == cycle_end {
                if input_gain < 1.0 {
                    input_sample_l *= input_gain;
                    input_sample_r *= input_gain;
                }
                if stages > 0.858 {
                    out_sample = (input_sample_l + self.prev_in_al) * 0.5;
                    self.prev_in_al = input_sample_l;
                    input_sample_l = out_sample;
                    out_sample = (input_sample_r + self.prev_in_ar) * 0.5;
                    self.prev_in_ar = input_sample_r;
                    input_sample_r = out_sample;
                } else {
                    self.prev_in_al = input_sample_l;
                    self.prev_in_ar = input_sample_r;
                }
                if stages > 0.66 {
                    out_sample = (input_sample_l + self.prev_in_bl) * 0.5;
                    self.prev_in_bl = input_sample_l;
                    input_sample_l = out_sample;
                    out_sample = (input_sample_r + self.prev_in_br) * 0.5;
                    self.prev_in_br = input_sample_r;
                    input_sample_r = out_sample;
                } else {
                    self.prev_in_bl = input_sample_l;
                    self.prev_in_br = input_sample_r;
                }
                if stages > 0.462 {
                    out_sample = (input_sample_l + self.prev_in_cl) * 0.5;
                    self.prev_in_cl = input_sample_l;
                    input_sample_l = out_sample;
                    out_sample = (input_sample_r + self.prev_in_cr) * 0.5;
                    self.prev_in_cr = input_sample_r;
                    input_sample_r = out_sample;
                } else {
                    self.prev_in_cl = input_sample_l;
                    self.prev_in_cr = input_sample_r;
                }
                if stages > 0.264 {
                    out_sample = (input_sample_l + self.prev_in_dl) * 0.5;
                    self.prev_in_dl = input_sample_l;
                    input_sample_l = out_sample;
                    out_sample = (input_sample_r + self.prev_in_dr) * 0.5;
                    self.prev_in_dr = input_sample_r;
                    input_sample_r = out_sample;
                } else {
                    self.prev_in_dl = input_sample_l;
                    self.prev_in_dr = input_sample_r;
                }
                if stages > 0.066 {
                    out_sample = (input_sample_l + self.prev_in_el) * 0.5;
                    self.prev_in_el = input_sample_l;
                    input_sample_l = out_sample;
                    out_sample = (input_sample_r + self.prev_in_er) * 0.5;
                    self.prev_in_er = input_sample_r;
                    input_sample_r = out_sample;
                } else {
                    self.prev_in_el = input_sample_l;
                    self.prev_in_er = input_sample_r;
                }
                self.feedback_cl *= 0.0625;
                self.feedback_lr *= 0.0625;
                self.feedback_a = self.feedback_a.clamp(0.0078125, 1.0);
                self.feedback_b = self.feedback_b.clamp(0.0078125, 1.0);
                self.feedback_cl *= self.feedback_a;
                self.feedback_lr *= self.feedback_b;
                self.feedback_a += f64::sin(if f64::abs(self.feedback_cl * 4.0) > 1.0 {
                    4.0
                } else {
                    f64::abs(self.feedback_cl * 4.0)
                }) * f64::powf(self.feedback_cl, 4.0);
                self.feedback_b += f64::sin(if f64::abs(self.feedback_lr * 4.0) > 1.0 {
                    4.0
                } else {
                    f64::abs(self.feedback_lr * 4.0)
                }) * f64::powf(self.feedback_lr, 4.0);
                self.feedback_cl *= 16.0;
                self.feedback_lr *= 16.0;
                self.feedback_dl *= 0.0625;
                self.feedback_pr *= 0.0625;
                self.feedback_c = self.feedback_c.clamp(0.0078125, 1.0);
                self.feedback_d = self.feedback_d.clamp(0.0078125, 1.0);
                self.feedback_dl *= self.feedback_c;
                self.feedback_pr *= self.feedback_d;
                self.feedback_c += f64::sin(if f64::abs(self.feedback_dl * 4.0) > 1.0 {
                    4.0
                } else {
                    f64::abs(self.feedback_dl * 4.0)
                }) * f64::powf(self.feedback_dl, 4.0);
                self.feedback_d += f64::sin(if f64::abs(self.feedback_pr * 4.0) > 1.0 {
                    4.0
                } else {
                    f64::abs(self.feedback_pr * 4.0)
                }) * f64::powf(self.feedback_pr, 4.0);
                self.feedback_dl *= 16.0;
                self.feedback_pr *= 16.0;
                let mut iir_amount: f64 = (self.feedback_a - 1.0) * -7e-05 + 1e-05;
                self.iir_a = self.iir_a * (1.0 - iir_amount) + self.feedback_cl * iir_amount;
                self.feedback_cl -= self.iir_a;
                self.iir_e = self.iir_e * (1.0 - iir_amount) + self.feedback_al * iir_amount;
                self.feedback_al -= self.iir_e;
                iir_amount = (self.feedback_b - 1.0) * -7e-05 + 1e-05;
                self.iir_b = self.iir_b * (1.0 - iir_amount) + self.feedback_lr * iir_amount;
                self.feedback_lr -= self.iir_b;
                self.iir_f = self.iir_f * (1.0 - iir_amount) + self.feedback_dr * iir_amount;
                self.feedback_dr -= self.iir_f;
                iir_amount = (self.feedback_c - 1.0) * -7e-05 + 1e-05;
                self.iir_c = self.iir_c * (1.0 - iir_amount) + self.feedback_dl * iir_amount;
                self.feedback_dl -= self.iir_c;
                self.iir_g = self.iir_g * (1.0 - iir_amount) + self.feedback_bl * iir_amount;
                self.feedback_bl -= self.iir_g;
                iir_amount = (self.feedback_d - 1.0) * -7e-05 + 1e-05;
                self.iir_d = self.iir_d * (1.0 - iir_amount) + self.feedback_pr * iir_amount;
                self.feedback_pr -= self.iir_d;
                self.iir_h = self.iir_h * (1.0 - iir_amount) + self.feedback_hr * iir_amount;
                self.feedback_hr -= self.iir_h;
                self.a_al[self.count_al as usize] = input_sample_l + self.feedback_al * regen;
                self.a_bl[self.count_bl as usize] = input_sample_l + self.feedback_bl * regen;
                self.a_cl[self.count_cl as usize] = input_sample_l + self.feedback_cl * regen;
                self.a_dl[self.count_dl as usize] = input_sample_l + self.feedback_dl * regen;
                self.a_dr[self.count_dr as usize] = input_sample_r + self.feedback_dr * regen;
                self.a_hr[self.count_hr as usize] = input_sample_r + self.feedback_hr * regen;
                self.a_lr[self.count_lr as usize] = input_sample_r + self.feedback_lr * regen;
                self.a_pr[self.count_pr as usize] = input_sample_r + self.feedback_pr * regen;
                self.count_al += 1;
                if self.count_al < 0 || self.count_al > SHORT_A {
                    self.count_al = 0;
                }
                self.count_bl += 1;
                if self.count_bl < 0 || self.count_bl > SHORT_B {
                    self.count_bl = 0;
                }
                self.count_cl += 1;
                if self.count_cl < 0 || self.count_cl > SHORT_C {
                    self.count_cl = 0;
                }
                self.count_dl += 1;
                if self.count_dl < 0 || self.count_dl > SHORT_D {
                    self.count_dl = 0;
                }
                self.count_dr += 1;
                if self.count_dr < 0 || self.count_dr > SHORT_D {
                    self.count_dr = 0;
                }
                self.count_hr += 1;
                if self.count_hr < 0 || self.count_hr > SHORT_H {
                    self.count_hr = 0;
                }
                self.count_lr += 1;
                if self.count_lr < 0 || self.count_lr > SHORT_L {
                    self.count_lr = 0;
                }
                self.count_pr += 1;
                if self.count_pr < 0 || self.count_pr > SHORT_P {
                    self.count_pr = 0;
                }
                let out_al: f64 = self.a_al[(self.count_al
                    - (if self.count_al > SHORT_A {
                        SHORT_A + 1
                    } else {
                        0
                    })) as usize];
                let mut out_bl: f64 = self.a_bl[(self.count_bl
                    - (if self.count_bl > SHORT_B {
                        SHORT_B + 1
                    } else {
                        0
                    })) as usize];
                let mut out_cl: f64 = self.a_cl[(self.count_cl
                    - (if self.count_cl > SHORT_C {
                        SHORT_C + 1
                    } else {
                        0
                    })) as usize];
                let out_dl: f64 = self.a_dl[(self.count_dl
                    - (if self.count_dl > SHORT_D {
                        SHORT_D + 1
                    } else {
                        0
                    })) as usize];
                let out_dr: f64 = self.a_dr[(self.count_dr
                    - (if self.count_dr > SHORT_D {
                        SHORT_D + 1
                    } else {
                        0
                    })) as usize];
                let mut out_hr: f64 = self.a_hr[(self.count_hr
                    - (if self.count_hr > SHORT_H {
                        SHORT_H + 1
                    } else {
                        0
                    })) as usize];
                let mut out_lr: f64 = self.a_lr[(self.count_lr
                    - (if self.count_lr > SHORT_L {
                        SHORT_L + 1
                    } else {
                        0
                    })) as usize];
                let out_pr: f64 = self.a_pr[(self.count_pr
                    - (if self.count_pr > SHORT_P {
                        SHORT_P + 1
                    } else {
                        0
                    })) as usize];
                if stages > 0.792 {
                    out_sample = (out_bl + self.prev_mulch_al) * 0.5;
                    self.prev_mulch_al = out_bl;
                    out_bl = out_sample;
                    out_sample = (out_hr + self.prev_mulch_ar) * 0.5;
                    self.prev_mulch_ar = out_hr;
                    out_hr = out_sample;
                } else {
                    self.prev_mulch_al = out_bl;
                    self.prev_mulch_ar = out_hr;
                }
                if stages > 0.99 {
                    out_sample = (out_cl + self.prev_mulch_el) * 0.5;
                    self.prev_mulch_el = out_cl;
                    out_cl = out_sample;
                    out_sample = (out_lr + self.prev_mulch_er) * 0.5;
                    self.prev_mulch_er = out_lr;
                    out_lr = out_sample;
                } else {
                    self.prev_mulch_el = out_cl;
                    self.prev_mulch_er = out_lr;
                }
                self.a_el[self.count_el as usize] = out_al - (out_bl + out_cl + out_dl);
                self.a_fl[self.count_fl as usize] = out_bl - (out_al + out_cl + out_dl);
                self.a_gl[self.count_gl as usize] = out_cl - (out_al + out_bl + out_dl);
                self.a_hl[self.count_hl as usize] = out_dl - (out_al + out_bl + out_cl);
                self.a_cr[self.count_cr as usize] = out_dr - (out_hr + out_lr + out_pr);
                self.a_gr[self.count_gr as usize] = out_hr - (out_dr + out_lr + out_pr);
                self.a_kr[self.count_kr as usize] = out_lr - (out_dr + out_hr + out_pr);
                self.a_or[self.count_or as usize] = out_pr - (out_dr + out_hr + out_lr);
                self.count_el += 1;
                if self.count_el < 0 || self.count_el > SHORT_E {
                    self.count_el = 0;
                }
                self.count_fl += 1;
                if self.count_fl < 0 || self.count_fl > SHORT_F {
                    self.count_fl = 0;
                }
                self.count_gl += 1;
                if self.count_gl < 0 || self.count_gl > SHORT_G {
                    self.count_gl = 0;
                }
                self.count_hl += 1;
                if self.count_hl < 0 || self.count_hl > SHORT_H {
                    self.count_hl = 0;
                }
                self.count_cr += 1;
                if self.count_cr < 0 || self.count_cr > SHORT_C {
                    self.count_cr = 0;
                }
                self.count_gr += 1;
                if self.count_gr < 0 || self.count_gr > SHORT_G {
                    self.count_gr = 0;
                }
                self.count_kr += 1;
                if self.count_kr < 0 || self.count_kr > SHORT_K {
                    self.count_kr = 0;
                }
                self.count_or += 1;
                if self.count_or < 0 || self.count_or > SHORT_O {
                    self.count_or = 0;
                }
                let out_el: f64 = self.a_el[(self.count_el
                    - (if self.count_el > SHORT_E {
                        SHORT_E + 1
                    } else {
                        0
                    })) as usize];
                let mut out_fl: f64 = self.a_fl[(self.count_fl
                    - (if self.count_fl > SHORT_F {
                        SHORT_F + 1
                    } else {
                        0
                    })) as usize];
                let out_gl: f64 = self.a_gl[(self.count_gl
                    - (if self.count_gl > SHORT_G {
                        SHORT_G + 1
                    } else {
                        0
                    })) as usize];
                let out_hl: f64 = self.a_hl[(self.count_hl
                    - (if self.count_hl > SHORT_H {
                        SHORT_H + 1
                    } else {
                        0
                    })) as usize];
                let out_cr: f64 = self.a_cr[(self.count_cr
                    - (if self.count_cr > SHORT_C {
                        SHORT_C + 1
                    } else {
                        0
                    })) as usize];
                let mut out_gr: f64 = self.a_gr[(self.count_gr
                    - (if self.count_gr > SHORT_G {
                        SHORT_G + 1
                    } else {
                        0
                    })) as usize];
                let out_kr: f64 = self.a_kr[(self.count_kr
                    - (if self.count_kr > SHORT_K {
                        SHORT_K + 1
                    } else {
                        0
                    })) as usize];
                let out_or: f64 = self.a_or[(self.count_or
                    - (if self.count_or > SHORT_O {
                        SHORT_O + 1
                    } else {
                        0
                    })) as usize];
                if stages > 0.594 {
                    out_sample = (out_fl + self.prev_mulch_bl) * 0.5;
                    self.prev_mulch_bl = out_fl;
                    out_fl = out_sample;
                    out_sample = (out_gr + self.prev_mulch_br) * 0.5;
                    self.prev_mulch_br = out_gr;
                    out_gr = out_sample;
                } else {
                    self.prev_mulch_bl = out_fl;
                    self.prev_mulch_br = out_gr;
                }
                self.a_il[self.count_il as usize] = out_el - (out_fl + out_gl + out_hl);
                self.a_jl[self.count_jl as usize] = out_fl - (out_el + out_gl + out_hl);
                self.a_kl[self.count_kl as usize] = out_gl - (out_el + out_fl + out_hl);
                self.a_ll[self.count_ll as usize] = out_hl - (out_el + out_fl + out_gl);
                self.a_br[self.count_br as usize] = out_cr - (out_gr + out_kr + out_or);
                self.a_fr[self.count_fr as usize] = out_gr - (out_cr + out_kr + out_or);
                self.a_jr[self.count_jr as usize] = out_kr - (out_cr + out_gr + out_or);
                self.a_nr[self.count_nr as usize] = out_or - (out_cr + out_gr + out_kr);
                self.count_il += 1;
                if self.count_il < 0 || self.count_il > SHORT_I {
                    self.count_il = 0;
                }
                self.count_jl += 1;
                if self.count_jl < 0 || self.count_jl > SHORT_J {
                    self.count_jl = 0;
                }
                self.count_kl += 1;
                if self.count_kl < 0 || self.count_kl > SHORT_K {
                    self.count_kl = 0;
                }
                self.count_ll += 1;
                if self.count_ll < 0 || self.count_ll > SHORT_L {
                    self.count_ll = 0;
                }
                self.count_br += 1;
                if self.count_br < 0 || self.count_br > SHORT_B {
                    self.count_br = 0;
                }
                self.count_fr += 1;
                if self.count_fr < 0 || self.count_fr > SHORT_F {
                    self.count_fr = 0;
                }
                self.count_jr += 1;
                if self.count_jr < 0 || self.count_jr > SHORT_J {
                    self.count_jr = 0;
                }
                self.count_nr += 1;
                if self.count_nr < 0 || self.count_nr > SHORT_N {
                    self.count_nr = 0;
                }
                let out_il: f64 = self.a_il[(self.count_il
                    - (if self.count_il > SHORT_I {
                        SHORT_I + 1
                    } else {
                        0
                    })) as usize];
                let mut out_jl: f64 = self.a_jl[(self.count_jl
                    - (if self.count_jl > SHORT_J {
                        SHORT_J + 1
                    } else {
                        0
                    })) as usize];
                let out_kl: f64 = self.a_kl[(self.count_kl
                    - (if self.count_kl > SHORT_K {
                        SHORT_K + 1
                    } else {
                        0
                    })) as usize];
                let out_ll: f64 = self.a_ll[(self.count_ll
                    - (if self.count_ll > SHORT_L {
                        SHORT_L + 1
                    } else {
                        0
                    })) as usize];
                let out_br: f64 = self.a_br[(self.count_br
                    - (if self.count_br > SHORT_B {
                        SHORT_B + 1
                    } else {
                        0
                    })) as usize];
                let mut out_fr: f64 = self.a_fr[(self.count_fr
                    - (if self.count_fr > SHORT_F {
                        SHORT_F + 1
                    } else {
                        0
                    })) as usize];
                let out_jr: f64 = self.a_jr[(self.count_jr
                    - (if self.count_jr > SHORT_J {
                        SHORT_J + 1
                    } else {
                        0
                    })) as usize];
                let out_nr: f64 = self.a_nr[(self.count_nr
                    - (if self.count_nr > SHORT_N {
                        SHORT_N + 1
                    } else {
                        0
                    })) as usize];
                if stages > 0.396 {
                    out_sample = (out_jl + self.prev_mulch_cl) * 0.5;
                    self.prev_mulch_cl = out_jl;
                    out_jl = out_sample;
                    out_sample = (out_fr + self.prev_mulch_cr) * 0.5;
                    self.prev_mulch_cr = out_fr;
                    out_fr = out_sample;
                } else {
                    self.prev_mulch_cl = out_jl;
                    self.prev_mulch_cr = out_fr;
                }
                self.a_ml[self.count_ml as usize] = out_il - (out_jl + out_kl + out_ll);
                self.a_nl[self.count_nl as usize] = out_jl - (out_il + out_kl + out_ll);
                self.a_ol[self.count_ol as usize] = out_kl - (out_il + out_jl + out_ll);
                self.a_pl[self.count_pl as usize] = out_ll - (out_il + out_jl + out_kl);
                self.a_ar[self.count_ar as usize] = out_br - (out_fr + out_jr + out_nr);
                self.a_er[self.count_er as usize] = out_fr - (out_br + out_jr + out_nr);
                self.a_ir[self.count_ir as usize] = out_jr - (out_br + out_fr + out_nr);
                self.a_mr[self.count_mr as usize] = out_nr - (out_br + out_fr + out_jr);
                self.count_ml += 1;
                if self.count_ml < 0 || self.count_ml > SHORT_M {
                    self.count_ml = 0;
                }
                self.count_nl += 1;
                if self.count_nl < 0 || self.count_nl > SHORT_N {
                    self.count_nl = 0;
                }
                self.count_ol += 1;
                if self.count_ol < 0 || self.count_ol > SHORT_O {
                    self.count_ol = 0;
                }
                self.count_pl += 1;
                if self.count_pl < 0 || self.count_pl > SHORT_P {
                    self.count_pl = 0;
                }
                self.count_ar += 1;
                if self.count_ar < 0 || self.count_ar > SHORT_A {
                    self.count_ar = 0;
                }
                self.count_er += 1;
                if self.count_er < 0 || self.count_er > SHORT_E {
                    self.count_er = 0;
                }
                self.count_ir += 1;
                if self.count_ir < 0 || self.count_ir > SHORT_I {
                    self.count_ir = 0;
                }
                self.count_mr += 1;
                if self.count_mr < 0 || self.count_mr > SHORT_M {
                    self.count_mr = 0;
                }
                let out_ml: f64 = self.a_ml[(self.count_ml
                    - (if self.count_ml > SHORT_M {
                        SHORT_M + 1
                    } else {
                        0
                    })) as usize];
                let mut out_nl: f64 = self.a_nl[(self.count_nl
                    - (if self.count_nl > SHORT_N {
                        SHORT_N + 1
                    } else {
                        0
                    })) as usize];
                let out_ol: f64 = self.a_ol[(self.count_ol
                    - (if self.count_ol > SHORT_O {
                        SHORT_O + 1
                    } else {
                        0
                    })) as usize];
                let out_pl: f64 = self.a_pl[(self.count_pl
                    - (if self.count_pl > SHORT_P {
                        SHORT_P + 1
                    } else {
                        0
                    })) as usize];
                let out_ar: f64 = self.a_ar[(self.count_ar
                    - (if self.count_ar > SHORT_A {
                        SHORT_A + 1
                    } else {
                        0
                    })) as usize];
                let mut out_er: f64 = self.a_er[(self.count_er
                    - (if self.count_er > SHORT_E {
                        SHORT_E + 1
                    } else {
                        0
                    })) as usize];
                let out_ir: f64 = self.a_ir[(self.count_ir
                    - (if self.count_ir > SHORT_I {
                        SHORT_I + 1
                    } else {
                        0
                    })) as usize];
                let out_mr: f64 = self.a_mr[(self.count_mr
                    - (if self.count_mr > SHORT_M {
                        SHORT_M + 1
                    } else {
                        0
                    })) as usize];
                if stages > 0.198 {
                    out_sample = (out_nl + self.prev_mulch_dl) * 0.5;
                    self.prev_mulch_dl = out_nl;
                    out_nl = out_sample;
                    out_sample = (out_er + self.prev_mulch_dr) * 0.5;
                    self.prev_mulch_dr = out_er;
                    out_er = out_sample;
                } else {
                    self.prev_mulch_dl = out_nl;
                    self.prev_mulch_dr = out_er;
                }
                self.feedback_dr = out_ml - (out_nl + out_ol + out_pl);
                self.feedback_al = out_ar - (out_er + out_ir + out_mr);
                out_sample = (self.feedback_dr + self.feedback_al) * 0.5;
                self.feedback_al = out_sample;
                self.feedback_dr = self.feedback_al;
                self.feedback_bl = out_nl - (out_ml + out_ol + out_pl);
                self.feedback_hr = out_er - (out_ar + out_ir + out_mr);
                self.feedback_cl = out_ol - (out_ml + out_nl + out_pl);
                self.feedback_lr = out_ir - (out_ar + out_er + out_mr);
                self.feedback_dl = out_pl - (out_ml + out_nl + out_ol);
                self.feedback_pr = out_mr - (out_ar + out_er + out_ir);
                input_sample_l = (out_ml + out_nl + out_ol + out_pl) / 8.0;
                input_sample_r = (out_ar + out_er + out_ir + out_mr) / 8.0;
                if stages > 0.924 {
                    out_sample = (input_sample_l + self.prev_out_al) * 0.5;
                    self.prev_out_al = input_sample_l;
                    input_sample_l = out_sample;
                    out_sample = (input_sample_r + self.prev_out_ar) * 0.5;
                    self.prev_out_ar = input_sample_r;
                    input_sample_r = out_sample;
                } else {
                    self.prev_out_al = input_sample_l;
                    self.prev_out_ar = input_sample_r;
                }
                if stages > 0.726 {
                    out_sample = (input_sample_l + self.prev_out_bl) * 0.5;
                    self.prev_out_bl = input_sample_l;
                    input_sample_l = out_sample;
                    out_sample = (input_sample_r + self.prev_out_br) * 0.5;
                    self.prev_out_br = input_sample_r;
                    input_sample_r = out_sample;
                } else {
                    self.prev_out_bl = input_sample_l;
                    self.prev_out_br = input_sample_r;
                }
                if stages > 0.528 {
                    out_sample = (input_sample_l + self.prev_out_cl) * 0.5;
                    self.prev_out_cl = input_sample_l;
                    input_sample_l = out_sample;
                    out_sample = (input_sample_r + self.prev_out_cr) * 0.5;
                    self.prev_out_cr = input_sample_r;
                    input_sample_r = out_sample;
                } else {
                    self.prev_out_cl = input_sample_l;
                    self.prev_out_cr = input_sample_r;
                }
                if stages > 0.33 {
                    out_sample = (input_sample_l + self.prev_out_dl) * 0.5;
                    self.prev_out_dl = input_sample_l;
                    input_sample_l = out_sample;
                    out_sample = (input_sample_r + self.prev_out_dr) * 0.5;
                    self.prev_out_dr = input_sample_r;
                    input_sample_r = out_sample;
                } else {
                    self.prev_out_dl = input_sample_l;
                    self.prev_out_dr = input_sample_r;
                }
                if stages > 0.132 {
                    out_sample = (input_sample_l + self.prev_out_el) * 0.5;
                    self.prev_out_el = input_sample_l;
                    input_sample_l = out_sample;
                    out_sample = (input_sample_r + self.prev_out_er) * 0.5;
                    self.prev_out_er = input_sample_r;
                    input_sample_r = out_sample;
                } else {
                    self.prev_out_el = input_sample_l;
                    self.prev_out_er = input_sample_r;
                }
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
            input_sample_l *= 0.5;
            input_sample_r *= 0.5;
            input_sample_l = input_sample_l.clamp(-2.0, 2.0);
            input_sample_r = input_sample_r.clamp(-2.0, 2.0);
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
            if stages > 0.924 {
                out_sample = (input_sample_l + self.final_out_al) * 0.5;
                self.final_out_al = input_sample_l;
                input_sample_l = out_sample;
                out_sample = (input_sample_r + self.final_out_ar) * 0.5;
                self.final_out_ar = input_sample_r;
                input_sample_r = out_sample;
            } else {
                self.final_out_al = input_sample_l;
                self.final_out_ar = input_sample_r;
            }
            if stages > 0.726 {
                out_sample = (input_sample_l + self.final_out_bl) * 0.5;
                self.final_out_bl = input_sample_l;
                input_sample_l = out_sample;
                out_sample = (input_sample_r + self.final_out_br) * 0.5;
                self.final_out_br = input_sample_r;
                input_sample_r = out_sample;
            } else {
                self.final_out_bl = input_sample_l;
                self.final_out_br = input_sample_r;
            }
            if stages > 0.528 {
                out_sample = (input_sample_l + self.final_out_cl) * 0.5;
                self.final_out_cl = input_sample_l;
                input_sample_l = out_sample;
                out_sample = (input_sample_r + self.final_out_cr) * 0.5;
                self.final_out_cr = input_sample_r;
                input_sample_r = out_sample;
            } else {
                self.final_out_cl = input_sample_l;
                self.final_out_cr = input_sample_r;
            }
            if stages > 0.33 {
                out_sample = (input_sample_l + self.final_out_dl) * 0.5;
                self.final_out_dl = input_sample_l;
                input_sample_l = out_sample;
                out_sample = (input_sample_r + self.final_out_dr) * 0.5;
                self.final_out_dr = input_sample_r;
                input_sample_r = out_sample;
            } else {
                self.final_out_dl = input_sample_l;
                self.final_out_dr = input_sample_r;
            }
            if stages > 0.132 {
                out_sample = (input_sample_l + self.final_out_el) * 0.5;
                self.final_out_el = input_sample_l;
                input_sample_l = out_sample;
                out_sample = (input_sample_r + self.final_out_er) * 0.5;
                self.final_out_er = input_sample_r;
                input_sample_r = out_sample;
            } else {
                self.final_out_el = input_sample_l;
                self.final_out_er = input_sample_r;
            }
            input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
            input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            input_sample_l = input_sample_l.clamp(-2.0, 2.0);
            input_sample_r = input_sample_r.clamp(-2.0, 2.0);
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
