//! MatrixVerb · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "MatrixVerb",
    "rsmxvb",
    &[
        Parameter::new("Filter", 1.0),
        Parameter::new("Damping", 0.0),
        Parameter::new("Speed", 0.0),
        Parameter::new("Vibrato", 0.0),
        Parameter::new("RmSize", 0.5),
        Parameter::new("Flavor", 0.5),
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
    count_m: i32,
    delay_m: i32,
    feedback_al: f64,
    vib_al: f64,
    depth_a: f64,
    feedback_bl: f64,
    vib_bl: f64,
    depth_b: f64,
    feedback_cl: f64,
    vib_cl: f64,
    depth_c: f64,
    feedback_dl: f64,
    vib_dl: f64,
    depth_d: f64,
    feedback_el: f64,
    vib_el: f64,
    depth_e: f64,
    feedback_fl: f64,
    vib_fl: f64,
    depth_f: f64,
    feedback_gl: f64,
    vib_gl: f64,
    depth_g: f64,
    feedback_hl: f64,
    vib_hl: f64,
    depth_h: f64,
    feedback_ar: f64,
    vib_ar: f64,
    feedback_br: f64,
    vib_br: f64,
    feedback_cr: f64,
    vib_cr: f64,
    feedback_dr: f64,
    vib_dr: f64,
    feedback_er: f64,
    vib_er: f64,
    feedback_fr: f64,
    vib_fr: f64,
    feedback_gr: f64,
    vib_gr: f64,
    feedback_hr: f64,
    vib_hr: f64,
    noise: crate::noise::Stereo,
    random: crate::noise::Random,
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
            count_m: 1,
            delay_m: 29,
            feedback_al: 0.0,
            vib_al: 0.0,
            depth_a: 0.003251,
            feedback_bl: 0.0,
            vib_bl: 0.0,
            depth_b: 0.002999,
            feedback_cl: 0.0,
            vib_cl: 0.0,
            depth_c: 0.002917,
            feedback_dl: 0.0,
            vib_dl: 0.0,
            depth_d: 0.002749,
            feedback_el: 0.0,
            vib_el: 0.0,
            depth_e: 0.002503,
            feedback_fl: 0.0,
            vib_fl: 0.0,
            depth_f: 0.002423,
            feedback_gl: 0.0,
            vib_gl: 0.0,
            depth_g: 0.002146,
            feedback_hl: 0.0,
            vib_hl: 0.0,
            depth_h: 0.002088,
            feedback_ar: 0.0,
            vib_ar: 0.0,
            feedback_br: 0.0,
            vib_br: 0.0,
            feedback_cr: 0.0,
            vib_cr: 0.0,
            feedback_dr: 0.0,
            vib_dr: 0.0,
            feedback_er: 0.0,
            vib_er: 0.0,
            feedback_fr: 0.0,
            vib_fr: 0.0,
            feedback_gr: 0.0,
            vib_gr: 0.0,
            feedback_hr: 0.0,
            vib_hr: 0.0,
            noise: crate::noise::Stereo::default(),
            random: crate::noise::Random::new(),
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
        {
            count = 0;
            while count < 3110 {
                state.a_ml[count as usize] = {
                    state.a_mr[count as usize] = 0.0;
                    state.a_mr[count as usize]
                };
                count += 1;
            }
        }
        state.vib_al = f64::from(i32::wrapping_mul(state.random.next_int(), -2147483647));
        state.vib_bl = f64::from(i32::wrapping_mul(state.random.next_int(), -2147483647));
        state.vib_cl = f64::from(i32::wrapping_mul(state.random.next_int(), -2147483647));
        state.vib_dl = f64::from(i32::wrapping_mul(state.random.next_int(), -2147483647));
        state.vib_el = f64::from(i32::wrapping_mul(state.random.next_int(), -2147483647));
        state.vib_fl = f64::from(i32::wrapping_mul(state.random.next_int(), -2147483647));
        state.vib_gl = f64::from(i32::wrapping_mul(state.random.next_int(), -2147483647));
        state.vib_hl = f64::from(i32::wrapping_mul(state.random.next_int(), -2147483647));
        state.vib_ar = f64::from(i32::wrapping_mul(state.random.next_int(), -2147483647));
        state.vib_br = f64::from(i32::wrapping_mul(state.random.next_int(), -2147483647));
        state.vib_cr = f64::from(i32::wrapping_mul(state.random.next_int(), -2147483647));
        state.vib_dr = f64::from(i32::wrapping_mul(state.random.next_int(), -2147483647));
        state.vib_er = f64::from(i32::wrapping_mul(state.random.next_int(), -2147483647));
        state.vib_fr = f64::from(i32::wrapping_mul(state.random.next_int(), -2147483647));
        state.vib_gr = f64::from(i32::wrapping_mul(state.random.next_int(), -2147483647));
        state.vib_hr = f64::from(i32::wrapping_mul(state.random.next_int(), -2147483647));
        state
    }
}

impl Kernel<7> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 7],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_filter, control_damping, control_speed, control_vibrato, control_rm_size, control_flavor, control_dry_wet] =
            params;
        self.biquad_c[0] = {
            self.biquad_b[0] = {
                self.biquad_a[0] = (f64::from(control_filter) * 9000.0 + 1000.0) / sample_rate;
                self.biquad_a[0]
            };
            self.biquad_b[0]
        };
        self.biquad_a[1] = 1.618033988749895;
        self.biquad_b[1] = 0.6180339887498949;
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
        let vib_speed: f64 = 0.06 + f64::from(control_speed);
        let vib_depth: f64 = (0.027 + f64::powf(f64::from(control_vibrato), 3.0)) * 100.0;
        let size = f64::powf(f64::from(control_rm_size), 2.0) * 90.0 + 10.0;
        let depth_factor: f64 = 1.0
            - f64::powf(
                1.0 - (0.82 - (f64::from(control_damping) * 0.5 + size * 0.002)),
                4.0,
            );
        let blend: f64 = 0.955 - size * 0.007;
        let mut crossmod = (f64::from(control_flavor) - 0.5) * 2.0;
        crossmod = f64::powf(crossmod, 3.0) * 0.5;
        let regen: f64 = depth_factor * (0.5 - f64::abs(crossmod) * 0.031);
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
        self.delay_m = (29.0 * size - 56.0 * size * f64::abs(crossmod)) as i32;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            self.a_ml[self.count_m as usize] = input_sample_l;
            self.a_mr[self.count_m as usize] = input_sample_r;
            self.count_m += 1;
            if self.count_m < 0 || self.count_m > self.delay_m {
                self.count_m = 0;
            }
            input_sample_l = self.a_ml[self.count_m as usize];
            input_sample_r = self.a_mr[self.count_m as usize];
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
            input_sample_l *= wet;
            input_sample_r *= wet;
            input_sample_l = f64::sin(input_sample_l);
            input_sample_r = f64::sin(input_sample_r);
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
            self.a_al[self.count_a as usize] = allpass_ll + self.feedback_al;
            self.a_bl[self.count_b as usize] = allpass_kl + self.feedback_bl;
            self.a_cl[self.count_c as usize] = allpass_jl + self.feedback_cl;
            self.a_dl[self.count_d as usize] = allpass_il + self.feedback_dl;
            self.a_el[self.count_e as usize] = allpass_il + self.feedback_el;
            self.a_fl[self.count_f as usize] = allpass_jl + self.feedback_fl;
            self.a_gl[self.count_g as usize] = allpass_kl + self.feedback_gl;
            self.a_hl[self.count_h as usize] = allpass_ll + self.feedback_hl;
            self.a_ar[self.count_a as usize] = allpass_lr + self.feedback_ar;
            self.a_br[self.count_b as usize] = allpass_kr + self.feedback_br;
            self.a_cr[self.count_c as usize] = allpass_jr + self.feedback_cr;
            self.a_dr[self.count_d as usize] = allpass_ir + self.feedback_dr;
            self.a_er[self.count_e as usize] = allpass_ir + self.feedback_er;
            self.a_fr[self.count_f as usize] = allpass_jr + self.feedback_fr;
            self.a_gr[self.count_g as usize] = allpass_kr + self.feedback_gr;
            self.a_hr[self.count_h as usize] = allpass_lr + self.feedback_hr;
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
            self.vib_al += self.depth_a * vib_speed;
            self.vib_bl += self.depth_b * vib_speed;
            self.vib_cl += self.depth_c * vib_speed;
            self.vib_dl += self.depth_d * vib_speed;
            self.vib_el += self.depth_e * vib_speed;
            self.vib_fl += self.depth_f * vib_speed;
            self.vib_gl += self.depth_g * vib_speed;
            self.vib_hl += self.depth_h * vib_speed;
            self.vib_ar += self.depth_a * vib_speed;
            self.vib_br += self.depth_b * vib_speed;
            self.vib_cr += self.depth_c * vib_speed;
            self.vib_dr += self.depth_d * vib_speed;
            self.vib_er += self.depth_e * vib_speed;
            self.vib_fr += self.depth_f * vib_speed;
            self.vib_gr += self.depth_g * vib_speed;
            self.vib_hr += self.depth_h * vib_speed;
            let offset_al: f64 = (f64::sin(self.vib_al) + 1.0) * vib_depth;
            let offset_bl: f64 = (f64::sin(self.vib_bl) + 1.0) * vib_depth;
            let offset_cl: f64 = (f64::sin(self.vib_cl) + 1.0) * vib_depth;
            let offset_dl: f64 = (f64::sin(self.vib_dl) + 1.0) * vib_depth;
            let offset_el: f64 = (f64::sin(self.vib_el) + 1.0) * vib_depth;
            let offset_fl: f64 = (f64::sin(self.vib_fl) + 1.0) * vib_depth;
            let offset_gl: f64 = (f64::sin(self.vib_gl) + 1.0) * vib_depth;
            let offset_hl: f64 = (f64::sin(self.vib_hl) + 1.0) * vib_depth;
            let offset_ar: f64 = (f64::sin(self.vib_ar) + 1.0) * vib_depth;
            let offset_br: f64 = (f64::sin(self.vib_br) + 1.0) * vib_depth;
            let offset_cr: f64 = (f64::sin(self.vib_cr) + 1.0) * vib_depth;
            let offset_dr: f64 = (f64::sin(self.vib_dr) + 1.0) * vib_depth;
            let offset_er: f64 = (f64::sin(self.vib_er) + 1.0) * vib_depth;
            let offset_fr: f64 = (f64::sin(self.vib_fr) + 1.0) * vib_depth;
            let offset_gr: f64 = (f64::sin(self.vib_gr) + 1.0) * vib_depth;
            let offset_hr: f64 = (f64::sin(self.vib_hr) + 1.0) * vib_depth;
            let working_al: i32 = (f64::from(self.count_a) + offset_al) as i32;
            let working_bl: i32 = (f64::from(self.count_b) + offset_bl) as i32;
            let working_cl: i32 = (f64::from(self.count_c) + offset_cl) as i32;
            let working_dl: i32 = (f64::from(self.count_d) + offset_dl) as i32;
            let working_el: i32 = (f64::from(self.count_e) + offset_el) as i32;
            let working_fl: i32 = (f64::from(self.count_f) + offset_fl) as i32;
            let working_gl: i32 = (f64::from(self.count_g) + offset_gl) as i32;
            let working_hl: i32 = (f64::from(self.count_h) + offset_hl) as i32;
            let working_ar: i32 = (f64::from(self.count_a) + offset_ar) as i32;
            let working_br: i32 = (f64::from(self.count_b) + offset_br) as i32;
            let working_cr: i32 = (f64::from(self.count_c) + offset_cr) as i32;
            let working_dr: i32 = (f64::from(self.count_d) + offset_dr) as i32;
            let working_er: i32 = (f64::from(self.count_e) + offset_er) as i32;
            let working_fr: i32 = (f64::from(self.count_f) + offset_fr) as i32;
            let working_gr: i32 = (f64::from(self.count_g) + offset_gr) as i32;
            let working_hr: i32 = (f64::from(self.count_h) + offset_hr) as i32;
            let mut interpol_al: f64 = self.a_al[(working_al
                - (if working_al > self.delay_a {
                    self.delay_a + 1
                } else {
                    0
                })) as usize]
                * (1.0 - (offset_al - f64::floor(offset_al)));
            interpol_al += self.a_al[(working_al + 1
                - (if working_al + 1 > self.delay_a {
                    self.delay_a + 1
                } else {
                    0
                })) as usize]
                * (offset_al - f64::floor(offset_al));
            let mut interpol_bl: f64 = self.a_bl[(working_bl
                - (if working_bl > self.delay_b {
                    self.delay_b + 1
                } else {
                    0
                })) as usize]
                * (1.0 - (offset_bl - f64::floor(offset_bl)));
            interpol_bl += self.a_bl[(working_bl + 1
                - (if working_bl + 1 > self.delay_b {
                    self.delay_b + 1
                } else {
                    0
                })) as usize]
                * (offset_bl - f64::floor(offset_bl));
            let mut interpol_cl: f64 = self.a_cl[(working_cl
                - (if working_cl > self.delay_c {
                    self.delay_c + 1
                } else {
                    0
                })) as usize]
                * (1.0 - (offset_cl - f64::floor(offset_cl)));
            interpol_cl += self.a_cl[(working_cl + 1
                - (if working_cl + 1 > self.delay_c {
                    self.delay_c + 1
                } else {
                    0
                })) as usize]
                * (offset_cl - f64::floor(offset_cl));
            let mut interpol_dl: f64 = self.a_dl[(working_dl
                - (if working_dl > self.delay_d {
                    self.delay_d + 1
                } else {
                    0
                })) as usize]
                * (1.0 - (offset_dl - f64::floor(offset_dl)));
            interpol_dl += self.a_dl[(working_dl + 1
                - (if working_dl + 1 > self.delay_d {
                    self.delay_d + 1
                } else {
                    0
                })) as usize]
                * (offset_dl - f64::floor(offset_dl));
            let mut interpol_el: f64 = self.a_el[(working_el
                - (if working_el > self.delay_e {
                    self.delay_e + 1
                } else {
                    0
                })) as usize]
                * (1.0 - (offset_el - f64::floor(offset_el)));
            interpol_el += self.a_el[(working_el + 1
                - (if working_el + 1 > self.delay_e {
                    self.delay_e + 1
                } else {
                    0
                })) as usize]
                * (offset_el - f64::floor(offset_el));
            let mut interpol_fl: f64 = self.a_fl[(working_fl
                - (if working_fl > self.delay_f {
                    self.delay_f + 1
                } else {
                    0
                })) as usize]
                * (1.0 - (offset_fl - f64::floor(offset_fl)));
            interpol_fl += self.a_fl[(working_fl + 1
                - (if working_fl + 1 > self.delay_f {
                    self.delay_f + 1
                } else {
                    0
                })) as usize]
                * (offset_fl - f64::floor(offset_fl));
            let mut interpol_gl: f64 = self.a_gl[(working_gl
                - (if working_gl > self.delay_g {
                    self.delay_g + 1
                } else {
                    0
                })) as usize]
                * (1.0 - (offset_gl - f64::floor(offset_gl)));
            interpol_gl += self.a_gl[(working_gl + 1
                - (if working_gl + 1 > self.delay_g {
                    self.delay_g + 1
                } else {
                    0
                })) as usize]
                * (offset_gl - f64::floor(offset_gl));
            let mut interpol_hl: f64 = self.a_hl[(working_hl
                - (if working_hl > self.delay_h {
                    self.delay_h + 1
                } else {
                    0
                })) as usize]
                * (1.0 - (offset_hl - f64::floor(offset_hl)));
            interpol_hl += self.a_hl[(working_hl + 1
                - (if working_hl + 1 > self.delay_h {
                    self.delay_h + 1
                } else {
                    0
                })) as usize]
                * (offset_hl - f64::floor(offset_hl));
            let mut interpol_ar: f64 = self.a_ar[(working_ar
                - (if working_ar > self.delay_a {
                    self.delay_a + 1
                } else {
                    0
                })) as usize]
                * (1.0 - (offset_ar - f64::floor(offset_ar)));
            interpol_ar += self.a_ar[(working_ar + 1
                - (if working_ar + 1 > self.delay_a {
                    self.delay_a + 1
                } else {
                    0
                })) as usize]
                * (offset_ar - f64::floor(offset_ar));
            let mut interpol_br: f64 = self.a_br[(working_br
                - (if working_br > self.delay_b {
                    self.delay_b + 1
                } else {
                    0
                })) as usize]
                * (1.0 - (offset_br - f64::floor(offset_br)));
            interpol_br += self.a_br[(working_br + 1
                - (if working_br + 1 > self.delay_b {
                    self.delay_b + 1
                } else {
                    0
                })) as usize]
                * (offset_br - f64::floor(offset_br));
            let mut interpol_cr: f64 = self.a_cr[(working_cr
                - (if working_cr > self.delay_c {
                    self.delay_c + 1
                } else {
                    0
                })) as usize]
                * (1.0 - (offset_cr - f64::floor(offset_cr)));
            interpol_cr += self.a_cr[(working_cr + 1
                - (if working_cr + 1 > self.delay_c {
                    self.delay_c + 1
                } else {
                    0
                })) as usize]
                * (offset_cr - f64::floor(offset_cr));
            let mut interpol_dr: f64 = self.a_dr[(working_dr
                - (if working_dr > self.delay_d {
                    self.delay_d + 1
                } else {
                    0
                })) as usize]
                * (1.0 - (offset_dr - f64::floor(offset_dr)));
            interpol_dr += self.a_dr[(working_dr + 1
                - (if working_dr + 1 > self.delay_d {
                    self.delay_d + 1
                } else {
                    0
                })) as usize]
                * (offset_dr - f64::floor(offset_dr));
            let mut interpol_er: f64 = self.a_er[(working_er
                - (if working_er > self.delay_e {
                    self.delay_e + 1
                } else {
                    0
                })) as usize]
                * (1.0 - (offset_er - f64::floor(offset_er)));
            interpol_er += self.a_er[(working_er + 1
                - (if working_er + 1 > self.delay_e {
                    self.delay_e + 1
                } else {
                    0
                })) as usize]
                * (offset_er - f64::floor(offset_er));
            let mut interpol_fr: f64 = self.a_fr[(working_fr
                - (if working_fr > self.delay_f {
                    self.delay_f + 1
                } else {
                    0
                })) as usize]
                * (1.0 - (offset_fr - f64::floor(offset_fr)));
            interpol_fr += self.a_fr[(working_fr + 1
                - (if working_fr + 1 > self.delay_f {
                    self.delay_f + 1
                } else {
                    0
                })) as usize]
                * (offset_fr - f64::floor(offset_fr));
            let mut interpol_gr: f64 = self.a_gr[(working_gr
                - (if working_gr > self.delay_g {
                    self.delay_g + 1
                } else {
                    0
                })) as usize]
                * (1.0 - (offset_gr - f64::floor(offset_gr)));
            interpol_gr += self.a_gr[(working_gr + 1
                - (if working_gr + 1 > self.delay_g {
                    self.delay_g + 1
                } else {
                    0
                })) as usize]
                * (offset_gr - f64::floor(offset_gr));
            let mut interpol_hr: f64 = self.a_hr[(working_hr
                - (if working_hr > self.delay_h {
                    self.delay_h + 1
                } else {
                    0
                })) as usize]
                * (1.0 - (offset_hr - f64::floor(offset_hr)));
            interpol_hr += self.a_hr[(working_hr + 1
                - (if working_hr + 1 > self.delay_h {
                    self.delay_h + 1
                } else {
                    0
                })) as usize]
                * (offset_hr - f64::floor(offset_hr));
            interpol_al = (1.0 - blend) * interpol_al
                + self.a_al[(working_al
                    - (if working_al > self.delay_a {
                        self.delay_a + 1
                    } else {
                        0
                    })) as usize]
                    * blend;
            interpol_bl = (1.0 - blend) * interpol_bl
                + self.a_bl[(working_bl
                    - (if working_bl > self.delay_b {
                        self.delay_b + 1
                    } else {
                        0
                    })) as usize]
                    * blend;
            interpol_cl = (1.0 - blend) * interpol_cl
                + self.a_cl[(working_cl
                    - (if working_cl > self.delay_c {
                        self.delay_c + 1
                    } else {
                        0
                    })) as usize]
                    * blend;
            interpol_dl = (1.0 - blend) * interpol_dl
                + self.a_dl[(working_dl
                    - (if working_dl > self.delay_d {
                        self.delay_d + 1
                    } else {
                        0
                    })) as usize]
                    * blend;
            interpol_el = (1.0 - blend) * interpol_el
                + self.a_el[(working_el
                    - (if working_el > self.delay_e {
                        self.delay_e + 1
                    } else {
                        0
                    })) as usize]
                    * blend;
            interpol_fl = (1.0 - blend) * interpol_fl
                + self.a_fl[(working_fl
                    - (if working_fl > self.delay_f {
                        self.delay_f + 1
                    } else {
                        0
                    })) as usize]
                    * blend;
            interpol_gl = (1.0 - blend) * interpol_gl
                + self.a_gl[(working_gl
                    - (if working_gl > self.delay_g {
                        self.delay_g + 1
                    } else {
                        0
                    })) as usize]
                    * blend;
            interpol_hl = (1.0 - blend) * interpol_hl
                + self.a_hl[(working_hl
                    - (if working_hl > self.delay_h {
                        self.delay_h + 1
                    } else {
                        0
                    })) as usize]
                    * blend;
            interpol_ar = (1.0 - blend) * interpol_ar
                + self.a_ar[(working_ar
                    - (if working_ar > self.delay_a {
                        self.delay_a + 1
                    } else {
                        0
                    })) as usize]
                    * blend;
            interpol_br = (1.0 - blend) * interpol_br
                + self.a_br[(working_br
                    - (if working_br > self.delay_b {
                        self.delay_b + 1
                    } else {
                        0
                    })) as usize]
                    * blend;
            interpol_cr = (1.0 - blend) * interpol_cr
                + self.a_cr[(working_cr
                    - (if working_cr > self.delay_c {
                        self.delay_c + 1
                    } else {
                        0
                    })) as usize]
                    * blend;
            interpol_dr = (1.0 - blend) * interpol_dr
                + self.a_dr[(working_dr
                    - (if working_dr > self.delay_d {
                        self.delay_d + 1
                    } else {
                        0
                    })) as usize]
                    * blend;
            interpol_er = (1.0 - blend) * interpol_er
                + self.a_er[(working_er
                    - (if working_er > self.delay_e {
                        self.delay_e + 1
                    } else {
                        0
                    })) as usize]
                    * blend;
            interpol_fr = (1.0 - blend) * interpol_fr
                + self.a_fr[(working_fr
                    - (if working_fr > self.delay_f {
                        self.delay_f + 1
                    } else {
                        0
                    })) as usize]
                    * blend;
            interpol_gr = (1.0 - blend) * interpol_gr
                + self.a_gr[(working_gr
                    - (if working_gr > self.delay_g {
                        self.delay_g + 1
                    } else {
                        0
                    })) as usize]
                    * blend;
            interpol_hr = (1.0 - blend) * interpol_hr
                + self.a_hr[(working_hr
                    - (if working_hr > self.delay_h {
                        self.delay_h + 1
                    } else {
                        0
                    })) as usize]
                    * blend;
            interpol_al = interpol_al * (1.0 - f64::abs(crossmod)) + interpol_el * crossmod;
            interpol_el = interpol_el * (1.0 - f64::abs(crossmod)) + interpol_al * crossmod;
            interpol_ar = interpol_ar * (1.0 - f64::abs(crossmod)) + interpol_er * crossmod;
            interpol_er = interpol_er * (1.0 - f64::abs(crossmod)) + interpol_ar * crossmod;
            self.feedback_al = (interpol_al - (interpol_bl + interpol_cl + interpol_dl)) * regen;
            self.feedback_bl = (interpol_bl - (interpol_al + interpol_cl + interpol_dl)) * regen;
            self.feedback_cl = (interpol_cl - (interpol_al + interpol_bl + interpol_dl)) * regen;
            self.feedback_dl = (interpol_dl - (interpol_al + interpol_bl + interpol_cl)) * regen;
            self.feedback_el = (interpol_el - (interpol_fl + interpol_gl + interpol_hl)) * regen;
            self.feedback_fl = (interpol_fl - (interpol_el + interpol_gl + interpol_hl)) * regen;
            self.feedback_gl = (interpol_gl - (interpol_el + interpol_fl + interpol_hl)) * regen;
            self.feedback_hl = (interpol_hl - (interpol_el + interpol_fl + interpol_gl)) * regen;
            self.feedback_ar = (interpol_ar - (interpol_br + interpol_cr + interpol_dr)) * regen;
            self.feedback_br = (interpol_br - (interpol_ar + interpol_cr + interpol_dr)) * regen;
            self.feedback_cr = (interpol_cr - (interpol_ar + interpol_br + interpol_dr)) * regen;
            self.feedback_dr = (interpol_dr - (interpol_ar + interpol_br + interpol_cr)) * regen;
            self.feedback_er = (interpol_er - (interpol_fr + interpol_gr + interpol_hr)) * regen;
            self.feedback_fr = (interpol_fr - (interpol_er + interpol_gr + interpol_hr)) * regen;
            self.feedback_gr = (interpol_gr - (interpol_er + interpol_fr + interpol_hr)) * regen;
            self.feedback_hr = (interpol_hr - (interpol_er + interpol_fr + interpol_gr)) * regen;
            input_sample_l = (interpol_al
                + interpol_bl
                + interpol_cl
                + interpol_dl
                + interpol_el
                + interpol_fl
                + interpol_gl
                + interpol_hl)
                / 8.0;
            input_sample_r = (interpol_ar
                + interpol_br
                + interpol_cr
                + interpol_dr
                + interpol_er
                + interpol_fr
                + interpol_gr
                + interpol_hr)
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
                input_sample_l += dry_sample_l * (1.0 - wet);
                input_sample_r += dry_sample_r * (1.0 - wet);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
