//! Infinity2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Infinity2",
    "rsinfj",
    &[
        Parameter::new("Filter", 1.0),
        Parameter::new("Size", 0.5),
        Parameter::new("Damping", 0.0),
        Parameter::new("Allpass", 1.0),
        Parameter::new("Feedback", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    biquad_a: [f64; 11],
    biquad_b: [f64; 11],
    biquad_c: [f64; 11],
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
    feedback_al: f64,
    feedback_bl: f64,
    feedback_cl: f64,
    feedback_dl: f64,
    feedback_el: f64,
    feedback_fl: f64,
    feedback_gl: f64,
    feedback_hl: f64,
    feedback_ar: f64,
    feedback_br: f64,
    feedback_cr: f64,
    feedback_dr: f64,
    feedback_er: f64,
    feedback_fr: f64,
    feedback_gr: f64,
    feedback_hr: f64,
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
            biquad_a: [0.0; 11],
            biquad_b: [0.0; 11],
            biquad_c: [0.0; 11],
            a_al: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_al), 0.0, 8111),
            a_bl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_bl), 0.0, 7511),
            a_cl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_cl), 0.0, 7311),
            a_dl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_dl), 0.0, 6911),
            a_el: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_el), 0.0, 6311),
            a_fl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_fl), 0.0, 6111),
            a_gl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_gl), 0.0, 5511),
            a_hl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_hl), 0.0, 4911),
            a_il: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_il), 0.0, 4511),
            a_jl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_jl), 0.0, 4311),
            a_kl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_kl), 0.0, 3911),
            a_ll: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ll), 0.0, 3311),
            a_ml: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ml), 0.0, 3111),
            a_ar: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ar), 0.0, 8111),
            a_br: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_br), 0.0, 7511),
            a_cr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_cr), 0.0, 7311),
            a_dr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_dr), 0.0, 6911),
            a_er: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_er), 0.0, 6311),
            a_fr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_fr), 0.0, 6111),
            a_gr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_gr), 0.0, 5511),
            a_hr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_hr), 0.0, 4911),
            a_ir: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ir), 0.0, 4511),
            a_jr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_jr), 0.0, 4311),
            a_kr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_kr), 0.0, 3911),
            a_lr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_lr), 0.0, 3311),
            a_mr: crate::buffer(old.map(|s| &mut s.a_mr), 0.0, 3111),
            count_a: 1,
            delay_a: 79,
            count_b: 1,
            delay_b: 73,
            count_c: 1,
            delay_c: 71,
            count_d: 1,
            delay_d: 67,
            count_e: 1,
            delay_e: 61,
            count_f: 1,
            delay_f: 59,
            count_g: 1,
            delay_g: 53,
            count_h: 1,
            delay_h: 47,
            count_i: 1,
            delay_i: 43,
            count_j: 1,
            delay_j: 41,
            count_k: 1,
            delay_k: 37,
            count_l: 1,
            delay_l: 31,
            feedback_al: 0.0,
            feedback_bl: 0.0,
            feedback_cl: 0.0,
            feedback_dl: 0.0,
            feedback_el: 0.0,
            feedback_fl: 0.0,
            feedback_gl: 0.0,
            feedback_hl: 0.0,
            feedback_ar: 0.0,
            feedback_br: 0.0,
            feedback_cr: 0.0,
            feedback_dr: 0.0,
            feedback_er: 0.0,
            feedback_fr: 0.0,
            feedback_gr: 0.0,
            feedback_hr: 0.0,
            noise: crate::noise::Stereo::default(),
        };
        state.feedback_al = state.feedback_ar;
        state.feedback_br = 0.0;
        state.feedback_bl = state.feedback_br;
        state.feedback_cr = 0.0;
        state.feedback_cl = state.feedback_cr;
        state.feedback_dr = 0.0;
        state.feedback_dl = state.feedback_dr;
        state.feedback_er = 0.0;
        state.feedback_el = state.feedback_er;
        state.feedback_fr = 0.0;
        state.feedback_fl = state.feedback_fr;
        state.feedback_gr = 0.0;
        state.feedback_gl = state.feedback_gr;
        state.feedback_hr = 0.0;
        state.feedback_hl = state.feedback_hr;
        let mut count: i32;
        {
            count = 0;
            while count < 8110 {
                state.a_al[count as usize] = {
                    state.a_ar[count as usize] = 0.0;
                    state.a_ar[count as usize]
                };
                count += 1;
            }
        }
        {
            count = 0;
            while count < 7510 {
                state.a_bl[count as usize] = {
                    state.a_br[count as usize] = 0.0;
                    state.a_br[count as usize]
                };
                count += 1;
            }
        }
        {
            count = 0;
            while count < 7310 {
                state.a_cl[count as usize] = {
                    state.a_cr[count as usize] = 0.0;
                    state.a_cr[count as usize]
                };
                count += 1;
            }
        }
        {
            count = 0;
            while count < 6910 {
                state.a_dl[count as usize] = {
                    state.a_dr[count as usize] = 0.0;
                    state.a_dr[count as usize]
                };
                count += 1;
            }
        }
        {
            count = 0;
            while count < 6310 {
                state.a_el[count as usize] = {
                    state.a_er[count as usize] = 0.0;
                    state.a_er[count as usize]
                };
                count += 1;
            }
        }
        {
            count = 0;
            while count < 6110 {
                state.a_fl[count as usize] = {
                    state.a_fr[count as usize] = 0.0;
                    state.a_fr[count as usize]
                };
                count += 1;
            }
        }
        {
            count = 0;
            while count < 5510 {
                state.a_gl[count as usize] = {
                    state.a_gr[count as usize] = 0.0;
                    state.a_gr[count as usize]
                };
                count += 1;
            }
        }
        {
            count = 0;
            while count < 4910 {
                state.a_hl[count as usize] = {
                    state.a_hr[count as usize] = 0.0;
                    state.a_hr[count as usize]
                };
                count += 1;
            }
        }
        {
            count = 0;
            while count < 4510 {
                state.a_il[count as usize] = {
                    state.a_ir[count as usize] = 0.0;
                    state.a_ir[count as usize]
                };
                count += 1;
            }
        }
        {
            count = 0;
            while count < 4310 {
                state.a_jl[count as usize] = {
                    state.a_jr[count as usize] = 0.0;
                    state.a_jr[count as usize]
                };
                count += 1;
            }
        }
        {
            count = 0;
            while count < 3910 {
                state.a_kl[count as usize] = {
                    state.a_kr[count as usize] = 0.0;
                    state.a_kr[count as usize]
                };
                count += 1;
            }
        }
        {
            count = 0;
            while count < 3310 {
                state.a_ll[count as usize] = {
                    state.a_lr[count as usize] = 0.0;
                    state.a_lr[count as usize]
                };
                count += 1;
            }
        }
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
        let &[control_filter, control_size, control_damping, control_allpass, control_feedback, control_dry_wet] =
            params;
        self.biquad_c[0] = {
            self.biquad_b[0] = {
                self.biquad_a[0] =
                    (f64::powf(f64::from(control_filter), 2.0) * 9900.0 + 100.0) / sample_rate;
                self.biquad_a[0]
            };
            self.biquad_b[0]
        };
        self.biquad_a[1] = 0.6180339887498949;
        self.biquad_b[1] = f64::from(control_filter) * 0.5 + 0.11803398874989485;
        self.biquad_c[1] = 0.5;
        let mut k = f64::tan(std::f64::consts::PI * self.biquad_a[0]);
        let mut norm: f64 = 1.0 / (1.0 + k / self.biquad_a[1] + k * k);
        self.biquad_a[2] = k * k * norm;
        self.biquad_a[3] = 2.0 * self.biquad_a[2];
        self.biquad_a[4] = self.biquad_a[2];
        self.biquad_a[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_a[6] = (1.0 - k / self.biquad_a[1] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.biquad_a[0]);
        norm = 1.0 / (1.0 + k / self.biquad_b[1] + k * k);
        self.biquad_b[2] = k * k * norm;
        self.biquad_b[3] = 2.0 * self.biquad_b[2];
        self.biquad_b[4] = self.biquad_b[2];
        self.biquad_b[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_b[6] = (1.0 - k / self.biquad_b[1] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.biquad_c[0]);
        norm = 1.0 / (1.0 + k / self.biquad_c[1] + k * k);
        self.biquad_c[2] = k * k * norm;
        self.biquad_c[3] = 2.0 * self.biquad_c[2];
        self.biquad_c[4] = self.biquad_c[2];
        self.biquad_c[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_c[6] = (1.0 - k / self.biquad_c[1] + k * k) * norm;
        let size = f64::powf(f64::from(control_size), 2.0) * 99.0 + 1.0;
        let damping = f64::powf(f64::from(control_damping), 2.0) * 0.5;
        let raw_pass = f64::from(control_allpass);
        let feedback: f64 = 1.0 - f64::powf(1.0 - f64::from(control_feedback), 4.0);
        let wet = f64::from(control_dry_wet);
        self.delay_a = (79.0 * size) as i32;
        self.delay_b = (73.0 * size) as i32;
        self.delay_c = (71.0 * size) as i32;
        self.delay_d = (67.0 * size) as i32;
        self.delay_e = (61.0 * size) as i32;
        self.delay_f = (59.0 * size) as i32;
        self.delay_g = (53.0 * size) as i32;
        self.delay_h = (47.0 * size) as i32;
        self.delay_i = (43.0 * size) as i32;
        self.delay_j = (41.0 * size) as i32;
        self.delay_k = (37.0 * size) as i32;
        self.delay_l = (31.0 * size) as i32;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            let mut temp_sample_l: f64 = input_sample_l * self.biquad_a[2] + self.biquad_a[7];
            self.biquad_a[7] = input_sample_l * self.biquad_a[3] - temp_sample_l * self.biquad_a[5]
                + self.biquad_a[8];
            self.biquad_a[8] = input_sample_l * self.biquad_a[4] - temp_sample_l * self.biquad_a[6];
            input_sample_l = temp_sample_l;
            let mut temp_sample_r: f64 = input_sample_r * self.biquad_a[2] + self.biquad_a[9];
            self.biquad_a[9] = input_sample_r * self.biquad_a[3] - temp_sample_r * self.biquad_a[5]
                + self.biquad_a[10];
            self.biquad_a[10] =
                input_sample_r * self.biquad_a[4] - temp_sample_r * self.biquad_a[6];
            input_sample_r = temp_sample_r;
            let mut allpass_il: f64 = input_sample_l;
            let mut allpass_jl: f64 = input_sample_l;
            let mut allpass_kl: f64 = input_sample_l;
            let mut allpass_ll: f64 = input_sample_l;
            let mut allpass_ir: f64 = input_sample_r;
            let mut allpass_jr: f64 = input_sample_r;
            let mut allpass_kr: f64 = input_sample_r;
            let mut allpass_lr: f64 = input_sample_r;
            let mut allpasstemp: i32 = self.count_i + 1;
            if allpasstemp < 0 || allpasstemp > self.delay_i {
                allpasstemp = 0;
            }
            allpass_il -= self.a_il[allpasstemp as usize] * 0.5;
            self.a_il[self.count_i as usize] = allpass_il;
            allpass_il *= 0.5;
            allpass_ir -= self.a_ir[allpasstemp as usize] * 0.5;
            self.a_ir[self.count_i as usize] = allpass_ir;
            allpass_ir *= 0.5;
            self.count_i += 1;
            if self.count_i < 0 || self.count_i > self.delay_i {
                self.count_i = 0;
            }
            allpass_il += self.a_il[self.count_i as usize];
            allpass_ir += self.a_ir[self.count_i as usize];
            allpasstemp = self.count_j + 1;
            if allpasstemp < 0 || allpasstemp > self.delay_j {
                allpasstemp = 0;
            }
            allpass_jl -= self.a_jl[allpasstemp as usize] * 0.5;
            self.a_jl[self.count_j as usize] = allpass_jl;
            allpass_jl *= 0.5;
            allpass_jr -= self.a_jr[allpasstemp as usize] * 0.5;
            self.a_jr[self.count_j as usize] = allpass_jr;
            allpass_jr *= 0.5;
            self.count_j += 1;
            if self.count_j < 0 || self.count_j > self.delay_j {
                self.count_j = 0;
            }
            allpass_jl += self.a_jl[self.count_j as usize];
            allpass_jr += self.a_jr[self.count_j as usize];
            allpasstemp = self.count_k + 1;
            if allpasstemp < 0 || allpasstemp > self.delay_k {
                allpasstemp = 0;
            }
            allpass_kl -= self.a_kl[allpasstemp as usize] * 0.5;
            self.a_kl[self.count_k as usize] = allpass_kl;
            allpass_kl *= 0.5;
            allpass_kr -= self.a_kr[allpasstemp as usize] * 0.5;
            self.a_kr[self.count_k as usize] = allpass_kr;
            allpass_kr *= 0.5;
            self.count_k += 1;
            if self.count_k < 0 || self.count_k > self.delay_k {
                self.count_k = 0;
            }
            allpass_kl += self.a_kl[self.count_k as usize];
            allpass_kr += self.a_kr[self.count_k as usize];
            allpasstemp = self.count_l + 1;
            if allpasstemp < 0 || allpasstemp > self.delay_l {
                allpasstemp = 0;
            }
            allpass_ll -= self.a_ll[allpasstemp as usize] * 0.5;
            self.a_ll[self.count_l as usize] = allpass_ll;
            allpass_ll *= 0.5;
            allpass_lr -= self.a_lr[allpasstemp as usize] * 0.5;
            self.a_lr[self.count_l as usize] = allpass_lr;
            allpass_lr *= 0.5;
            self.count_l += 1;
            if self.count_l < 0 || self.count_l > self.delay_l {
                self.count_l = 0;
            }
            allpass_ll += self.a_ll[self.count_l as usize];
            allpass_lr += self.a_lr[self.count_l as usize];
            if raw_pass != 1.0 {
                allpass_il = allpass_il * raw_pass + dry_sample_l * (1.0 - raw_pass);
                allpass_jl = allpass_jl * raw_pass + dry_sample_l * (1.0 - raw_pass);
                allpass_kl = allpass_kl * raw_pass + dry_sample_l * (1.0 - raw_pass);
                allpass_ll = allpass_ll * raw_pass + dry_sample_l * (1.0 - raw_pass);
                allpass_ir = allpass_ir * raw_pass + dry_sample_r * (1.0 - raw_pass);
                allpass_jr = allpass_jr * raw_pass + dry_sample_r * (1.0 - raw_pass);
                allpass_kr = allpass_kr * raw_pass + dry_sample_r * (1.0 - raw_pass);
                allpass_lr = allpass_lr * raw_pass + dry_sample_r * (1.0 - raw_pass);
            }
            self.a_al[self.count_a as usize] = allpass_il + self.feedback_al * feedback;
            self.a_bl[self.count_b as usize] = allpass_jl + self.feedback_bl * feedback;
            self.a_cl[self.count_c as usize] = allpass_kl + self.feedback_cl * feedback;
            self.a_dl[self.count_d as usize] = allpass_ll + self.feedback_dl * feedback;
            self.a_el[self.count_e as usize] = allpass_il + self.feedback_el * feedback;
            self.a_fl[self.count_f as usize] = allpass_jl + self.feedback_fl * feedback;
            self.a_gl[self.count_g as usize] = allpass_kl + self.feedback_gl * feedback;
            self.a_hl[self.count_h as usize] = allpass_ll + self.feedback_hl * feedback;
            self.a_ar[self.count_a as usize] = allpass_ir + self.feedback_ar * feedback;
            self.a_br[self.count_b as usize] = allpass_jr + self.feedback_br * feedback;
            self.a_cr[self.count_c as usize] = allpass_kr + self.feedback_cr * feedback;
            self.a_dr[self.count_d as usize] = allpass_lr + self.feedback_dr * feedback;
            self.a_er[self.count_e as usize] = allpass_ir + self.feedback_er * feedback;
            self.a_fr[self.count_f as usize] = allpass_jr + self.feedback_fr * feedback;
            self.a_gr[self.count_g as usize] = allpass_kr + self.feedback_gr * feedback;
            self.a_hr[self.count_h as usize] = allpass_lr + self.feedback_hr * feedback;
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
            let mut infinite_al: f64 = self.a_al[(self.count_a
                - (if self.count_a > self.delay_a {
                    self.delay_a + 1
                } else {
                    0
                })) as usize]
                * (1.0 - (damping - f64::floor(damping)));
            infinite_al += self.a_al[(self.count_a + 1
                - (if self.count_a + 1 > self.delay_a {
                    self.delay_a + 1
                } else {
                    0
                })) as usize]
                * (damping - f64::floor(damping));
            let mut infinite_bl: f64 = self.a_bl[(self.count_b
                - (if self.count_b > self.delay_b {
                    self.delay_b + 1
                } else {
                    0
                })) as usize]
                * (1.0 - (damping - f64::floor(damping)));
            infinite_bl += self.a_bl[(self.count_b + 1
                - (if self.count_b + 1 > self.delay_b {
                    self.delay_b + 1
                } else {
                    0
                })) as usize]
                * (damping - f64::floor(damping));
            let mut infinite_cl: f64 = self.a_cl[(self.count_c
                - (if self.count_c > self.delay_c {
                    self.delay_c + 1
                } else {
                    0
                })) as usize]
                * (1.0 - (damping - f64::floor(damping)));
            infinite_cl += self.a_cl[(self.count_c + 1
                - (if self.count_c + 1 > self.delay_c {
                    self.delay_c + 1
                } else {
                    0
                })) as usize]
                * (damping - f64::floor(damping));
            let mut infinite_dl: f64 = self.a_dl[(self.count_d
                - (if self.count_d > self.delay_d {
                    self.delay_d + 1
                } else {
                    0
                })) as usize]
                * (1.0 - (damping - f64::floor(damping)));
            infinite_dl += self.a_dl[(self.count_d + 1
                - (if self.count_d + 1 > self.delay_d {
                    self.delay_d + 1
                } else {
                    0
                })) as usize]
                * (damping - f64::floor(damping));
            let mut infinite_ar: f64 = self.a_ar[(self.count_a
                - (if self.count_a > self.delay_a {
                    self.delay_a + 1
                } else {
                    0
                })) as usize]
                * (1.0 - (damping - f64::floor(damping)));
            infinite_ar += self.a_ar[(self.count_a + 1
                - (if self.count_a + 1 > self.delay_a {
                    self.delay_a + 1
                } else {
                    0
                })) as usize]
                * (damping - f64::floor(damping));
            let mut infinite_br: f64 = self.a_br[(self.count_b
                - (if self.count_b > self.delay_b {
                    self.delay_b + 1
                } else {
                    0
                })) as usize]
                * (1.0 - (damping - f64::floor(damping)));
            infinite_br += self.a_br[(self.count_b + 1
                - (if self.count_b + 1 > self.delay_b {
                    self.delay_b + 1
                } else {
                    0
                })) as usize]
                * (damping - f64::floor(damping));
            let mut infinite_cr: f64 = self.a_cr[(self.count_c
                - (if self.count_c > self.delay_c {
                    self.delay_c + 1
                } else {
                    0
                })) as usize]
                * (1.0 - (damping - f64::floor(damping)));
            infinite_cr += self.a_cr[(self.count_c + 1
                - (if self.count_c + 1 > self.delay_c {
                    self.delay_c + 1
                } else {
                    0
                })) as usize]
                * (damping - f64::floor(damping));
            let mut infinite_dr: f64 = self.a_dr[(self.count_d
                - (if self.count_d > self.delay_d {
                    self.delay_d + 1
                } else {
                    0
                })) as usize]
                * (1.0 - (damping - f64::floor(damping)));
            infinite_dr += self.a_dr[(self.count_d + 1
                - (if self.count_d + 1 > self.delay_d {
                    self.delay_d + 1
                } else {
                    0
                })) as usize]
                * (damping - f64::floor(damping));
            let mut infinite_el: f64 = self.a_el[(self.count_e
                - (if self.count_e > self.delay_e {
                    self.delay_e + 1
                } else {
                    0
                })) as usize]
                * (1.0 - (damping - f64::floor(damping)));
            infinite_el += self.a_el[(self.count_e + 1
                - (if self.count_e + 1 > self.delay_e {
                    self.delay_e + 1
                } else {
                    0
                })) as usize]
                * (damping - f64::floor(damping));
            let mut infinite_fl: f64 = self.a_fl[(self.count_f
                - (if self.count_f > self.delay_f {
                    self.delay_f + 1
                } else {
                    0
                })) as usize]
                * (1.0 - (damping - f64::floor(damping)));
            infinite_fl += self.a_fl[(self.count_f + 1
                - (if self.count_f + 1 > self.delay_f {
                    self.delay_f + 1
                } else {
                    0
                })) as usize]
                * (damping - f64::floor(damping));
            let mut infinite_gl: f64 = self.a_gl[(self.count_g
                - (if self.count_g > self.delay_g {
                    self.delay_g + 1
                } else {
                    0
                })) as usize]
                * (1.0 - (damping - f64::floor(damping)));
            infinite_gl += self.a_gl[(self.count_g + 1
                - (if self.count_g + 1 > self.delay_g {
                    self.delay_g + 1
                } else {
                    0
                })) as usize]
                * (damping - f64::floor(damping));
            let mut infinite_hl: f64 = self.a_hl[(self.count_h
                - (if self.count_h > self.delay_h {
                    self.delay_h + 1
                } else {
                    0
                })) as usize]
                * (1.0 - (damping - f64::floor(damping)));
            infinite_hl += self.a_hl[(self.count_h + 1
                - (if self.count_h + 1 > self.delay_h {
                    self.delay_h + 1
                } else {
                    0
                })) as usize]
                * (damping - f64::floor(damping));
            let mut infinite_er: f64 = self.a_er[(self.count_e
                - (if self.count_e > self.delay_e {
                    self.delay_e + 1
                } else {
                    0
                })) as usize]
                * (1.0 - (damping - f64::floor(damping)));
            infinite_er += self.a_er[(self.count_e + 1
                - (if self.count_e + 1 > self.delay_e {
                    self.delay_e + 1
                } else {
                    0
                })) as usize]
                * (damping - f64::floor(damping));
            let mut infinite_fr: f64 = self.a_fr[(self.count_f
                - (if self.count_f > self.delay_f {
                    self.delay_f + 1
                } else {
                    0
                })) as usize]
                * (1.0 - (damping - f64::floor(damping)));
            infinite_fr += self.a_fr[(self.count_f + 1
                - (if self.count_f + 1 > self.delay_f {
                    self.delay_f + 1
                } else {
                    0
                })) as usize]
                * (damping - f64::floor(damping));
            let mut infinite_gr: f64 = self.a_gr[(self.count_g
                - (if self.count_g > self.delay_g {
                    self.delay_g + 1
                } else {
                    0
                })) as usize]
                * (1.0 - (damping - f64::floor(damping)));
            infinite_gr += self.a_gr[(self.count_g + 1
                - (if self.count_g + 1 > self.delay_g {
                    self.delay_g + 1
                } else {
                    0
                })) as usize]
                * (damping - f64::floor(damping));
            let mut infinite_hr: f64 = self.a_hr[(self.count_h
                - (if self.count_h > self.delay_h {
                    self.delay_h + 1
                } else {
                    0
                })) as usize]
                * (1.0 - (damping - f64::floor(damping)));
            infinite_hr += self.a_hr[(self.count_h + 1
                - (if self.count_h + 1 > self.delay_h {
                    self.delay_h + 1
                } else {
                    0
                })) as usize]
                * (damping - f64::floor(damping));
            let dial_back_al = crate::math::infinity_feedback_gain(infinite_al);
            let dial_back_el = crate::math::infinity_feedback_gain(infinite_el);
            let dial_back_dry_l = crate::math::infinity_feedback_gain(dry_sample_l);
            let dial_back_ar = crate::math::infinity_feedback_gain(infinite_ar);
            let dial_back_er = crate::math::infinity_feedback_gain(infinite_er);
            let dial_back_dry_r = crate::math::infinity_feedback_gain(dry_sample_r);
            self.feedback_al =
                (infinite_al - (infinite_bl + infinite_cl + infinite_dl)) * dial_back_al;
            self.feedback_bl =
                (infinite_bl - (infinite_al + infinite_cl + infinite_dl)) * dial_back_dry_l;
            self.feedback_cl =
                (infinite_cl - (infinite_al + infinite_bl + infinite_dl)) * dial_back_dry_l;
            self.feedback_dl =
                (infinite_dl - (infinite_al + infinite_bl + infinite_cl)) * dial_back_dry_l;
            self.feedback_el =
                (infinite_el - (infinite_fl + infinite_gl + infinite_hl)) * dial_back_el;
            self.feedback_fl =
                (infinite_fl - (infinite_el + infinite_gl + infinite_hl)) * dial_back_dry_l;
            self.feedback_gl =
                (infinite_gl - (infinite_el + infinite_fl + infinite_hl)) * dial_back_dry_l;
            self.feedback_hl =
                (infinite_hl - (infinite_el + infinite_fl + infinite_gl)) * dial_back_dry_l;
            self.feedback_ar =
                (infinite_ar - (infinite_br + infinite_cr + infinite_dr)) * dial_back_ar;
            self.feedback_br =
                (infinite_br - (infinite_ar + infinite_cr + infinite_dr)) * dial_back_dry_r;
            self.feedback_cr =
                (infinite_cr - (infinite_ar + infinite_br + infinite_dr)) * dial_back_dry_r;
            self.feedback_dr =
                (infinite_dr - (infinite_ar + infinite_br + infinite_cr)) * dial_back_dry_r;
            self.feedback_er =
                (infinite_er - (infinite_fr + infinite_gr + infinite_hr)) * dial_back_er;
            self.feedback_fr =
                (infinite_fr - (infinite_er + infinite_gr + infinite_hr)) * dial_back_dry_r;
            self.feedback_gr =
                (infinite_gr - (infinite_er + infinite_fr + infinite_hr)) * dial_back_dry_r;
            self.feedback_hr =
                (infinite_hr - (infinite_er + infinite_fr + infinite_gr)) * dial_back_dry_r;
            input_sample_l = (infinite_al
                + infinite_bl
                + infinite_cl
                + infinite_dl
                + infinite_el
                + infinite_fl
                + infinite_gl
                + infinite_hl)
                / 8.0;
            input_sample_r = (infinite_ar
                + infinite_br
                + infinite_cr
                + infinite_dr
                + infinite_er
                + infinite_fr
                + infinite_gr
                + infinite_hr)
                / 8.0;
            temp_sample_l = input_sample_l * self.biquad_b[2] + self.biquad_b[7];
            self.biquad_b[7] = input_sample_l * self.biquad_b[3] - temp_sample_l * self.biquad_b[5]
                + self.biquad_b[8];
            self.biquad_b[8] = input_sample_l * self.biquad_b[4] - temp_sample_l * self.biquad_b[6];
            input_sample_l = temp_sample_l;
            temp_sample_r = input_sample_r * self.biquad_b[2] + self.biquad_b[9];
            self.biquad_b[9] = input_sample_r * self.biquad_b[3] - temp_sample_r * self.biquad_b[5]
                + self.biquad_b[10];
            self.biquad_b[10] =
                input_sample_r * self.biquad_b[4] - temp_sample_r * self.biquad_b[6];
            input_sample_r = temp_sample_r;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            input_sample_l = f64::asin(input_sample_l);
            input_sample_r = f64::asin(input_sample_r);
            temp_sample_l = input_sample_l * self.biquad_c[2] + self.biquad_c[7];
            self.biquad_c[7] = input_sample_l * self.biquad_c[3] - temp_sample_l * self.biquad_c[5]
                + self.biquad_c[8];
            self.biquad_c[8] = input_sample_l * self.biquad_c[4] - temp_sample_l * self.biquad_c[6];
            input_sample_l = temp_sample_l;
            temp_sample_r = input_sample_r * self.biquad_c[2] + self.biquad_c[9];
            self.biquad_c[9] = input_sample_r * self.biquad_c[3] - temp_sample_r * self.biquad_c[5]
                + self.biquad_c[10];
            self.biquad_c[10] =
                input_sample_r * self.biquad_c[4] - temp_sample_r * self.biquad_c[6];
            input_sample_r = temp_sample_r;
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
