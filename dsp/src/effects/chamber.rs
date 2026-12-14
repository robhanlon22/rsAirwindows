//! Chamber · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Chamber",
    "rscham",
    &[
        Parameter::new("Bigness", 0.35),
        Parameter::new("Longness", 0.35),
        Parameter::new("Liteness", 0.35),
        Parameter::new("Darkness", 0.35),
        Parameter::new("Wetness", 0.35),
    ],
);

#[derive(Debug)]
struct State {
    iir_al: f64,
    iir_bl: f64,
    iir_cl: f64,
    a_el: Box<[f64]>,
    a_fl: Box<[f64]>,
    a_gl: Box<[f64]>,
    a_hl: Box<[f64]>,
    a_al: Box<[f64]>,
    a_bl: Box<[f64]>,
    a_cl: Box<[f64]>,
    a_dl: Box<[f64]>,
    a_il: Box<[f64]>,
    a_jl: Box<[f64]>,
    a_kl: Box<[f64]>,
    a_ll: [f64; 101],
    feedback_al: f64,
    feedback_bl: f64,
    feedback_cl: f64,
    feedback_dl: f64,
    previous_al: f64,
    previous_bl: f64,
    previous_cl: f64,
    previous_dl: f64,
    last_ref_l: [f64; 10],
    iir_ar: f64,
    iir_br: f64,
    iir_cr: f64,
    a_er: Box<[f64]>,
    a_fr: Box<[f64]>,
    a_gr: Box<[f64]>,
    a_hr: Box<[f64]>,
    a_ar: Box<[f64]>,
    a_br: Box<[f64]>,
    a_cr: Box<[f64]>,
    a_dr: Box<[f64]>,
    a_ir: Box<[f64]>,
    a_jr: Box<[f64]>,
    a_kr: Box<[f64]>,
    a_lr: [f64; 101],
    feedback_ar: f64,
    feedback_br: f64,
    feedback_cr: f64,
    feedback_dr: f64,
    previous_ar: f64,
    previous_br: f64,
    previous_cr: f64,
    previous_dr: f64,
    last_ref_r: [f64; 10],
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
            iir_cl: 0.0,
            a_el: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_el), 0.0, 20000),
            a_fl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_fl), 0.0, 12361),
            a_gl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_gl), 0.0, 7640),
            a_hl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_hl), 0.0, 4722),
            a_al: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_al), 0.0, 2916),
            a_bl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_bl), 0.0, 1804),
            a_cl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_cl), 0.0, 1115),
            a_dl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_dl), 0.0, 689),
            a_il: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_il), 0.0, 426),
            a_jl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_jl), 0.0, 264),
            a_kl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_kl), 0.0, 163),
            a_ll: [0.0; 101],
            feedback_al: 0.0,
            feedback_bl: 0.0,
            feedback_cl: 0.0,
            feedback_dl: 0.0,
            previous_al: 0.0,
            previous_bl: 0.0,
            previous_cl: 0.0,
            previous_dl: 0.0,
            last_ref_l: [0.0; 10],
            iir_ar: 0.0,
            iir_br: 0.0,
            iir_cr: 0.0,
            a_er: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_er), 0.0, 20000),
            a_fr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_fr), 0.0, 12361),
            a_gr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_gr), 0.0, 7640),
            a_hr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_hr), 0.0, 4722),
            a_ar: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ar), 0.0, 2916),
            a_br: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_br), 0.0, 1804),
            a_cr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_cr), 0.0, 1115),
            a_dr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_dr), 0.0, 689),
            a_ir: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ir), 0.0, 426),
            a_jr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_jr), 0.0, 264),
            a_kr: crate::buffer(old.map(|s| &mut s.a_kr), 0.0, 163),
            a_lr: [0.0; 101],
            feedback_ar: 0.0,
            feedback_br: 0.0,
            feedback_cr: 0.0,
            feedback_dr: 0.0,
            previous_ar: 0.0,
            previous_br: 0.0,
            previous_cr: 0.0,
            previous_dr: 0.0,
            last_ref_r: [0.0; 10],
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
            cycle: 0,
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
        let &[control_bigness, control_longness, control_liteness, control_darkness, control_wetness] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let mut cycle_end: i32 = f64::floor(overallscale) as i32;
        cycle_end = cycle_end.clamp(1, 4);
        if self.cycle > cycle_end - 1 {
            self.cycle = cycle_end - 1;
        }
        let size = f64::powf(f64::from(control_bigness), 2.0) * 0.9 + 0.1;
        let regen: f64 = (1.0 - f64::powf(1.0 - f64::from(control_longness), 6.0)) * 0.123;
        let highpass = f64::powf(f64::from(control_liteness), 2.0) / f64::sqrt(overallscale);
        let lowpass: f64 =
            (1.0 - f64::powf(f64::from(control_darkness), 2.0)) / f64::sqrt(overallscale);
        let interpolate: f64 = size * 0.381966011250105;
        let mut wet = f64::from(control_wetness) * 2.0;
        let mut dry: f64 = 2.0 - wet;
        wet = wet.clamp(0.0, 1.0);
        dry = dry.clamp(0.0, 1.0);
        self.delay_e = (19900.0 * size) as i32;
        self.delay_f = (f64::from(self.delay_e) * 0.6180339887498949) as i32;
        self.delay_g = (f64::from(self.delay_f) * 0.6180339887498949) as i32;
        self.delay_h = (f64::from(self.delay_g) * 0.6180339887498949) as i32;
        self.delay_a = (f64::from(self.delay_h) * 0.6180339887498949) as i32;
        self.delay_b = (f64::from(self.delay_a) * 0.6180339887498949) as i32;
        self.delay_c = (f64::from(self.delay_b) * 0.6180339887498949) as i32;
        self.delay_d = (f64::from(self.delay_c) * 0.6180339887498949) as i32;
        self.delay_i = (f64::from(self.delay_d) * 0.6180339887498949) as i32;
        self.delay_j = (f64::from(self.delay_i) * 0.6180339887498949) as i32;
        self.delay_k = (f64::from(self.delay_j) * 0.6180339887498949) as i32;
        self.delay_l = (f64::from(self.delay_k) * 0.6180339887498949) as i32;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut dry_sample_l: f64 = input_sample_l;
            let mut dry_sample_r: f64 = input_sample_r;
            self.iir_cl = self.iir_cl * (1.0 - highpass) + input_sample_l * highpass;
            input_sample_l -= self.iir_cl;
            self.iir_cr = self.iir_cr * (1.0 - highpass) + input_sample_r * highpass;
            input_sample_r -= self.iir_cr;
            self.iir_al = self.iir_al * (1.0 - lowpass) + input_sample_l * lowpass;
            input_sample_l = self.iir_al;
            self.iir_ar = self.iir_ar * (1.0 - lowpass) + input_sample_r * lowpass;
            input_sample_r = self.iir_ar;
            self.cycle += 1;
            if self.cycle == cycle_end {
                self.feedback_al =
                    self.feedback_al * (1.0 - interpolate) + self.previous_al * interpolate;
                self.previous_al = self.feedback_al;
                self.feedback_bl =
                    self.feedback_bl * (1.0 - interpolate) + self.previous_bl * interpolate;
                self.previous_bl = self.feedback_bl;
                self.feedback_cl =
                    self.feedback_cl * (1.0 - interpolate) + self.previous_cl * interpolate;
                self.previous_cl = self.feedback_cl;
                self.feedback_dl =
                    self.feedback_dl * (1.0 - interpolate) + self.previous_dl * interpolate;
                self.previous_dl = self.feedback_dl;
                self.feedback_ar =
                    self.feedback_ar * (1.0 - interpolate) + self.previous_ar * interpolate;
                self.previous_ar = self.feedback_ar;
                self.feedback_br =
                    self.feedback_br * (1.0 - interpolate) + self.previous_br * interpolate;
                self.previous_br = self.feedback_br;
                self.feedback_cr =
                    self.feedback_cr * (1.0 - interpolate) + self.previous_cr * interpolate;
                self.previous_cr = self.feedback_cr;
                self.feedback_dr =
                    self.feedback_dr * (1.0 - interpolate) + self.previous_dr * interpolate;
                self.previous_dr = self.feedback_dr;
                self.a_il[self.count_i as usize] = input_sample_l + self.feedback_al * regen;
                self.a_jl[self.count_j as usize] = input_sample_l + self.feedback_bl * regen;
                self.a_kl[self.count_k as usize] = input_sample_l + self.feedback_cl * regen;
                self.a_ll[self.count_l as usize] = input_sample_l + self.feedback_dl * regen;
                self.a_ir[self.count_i as usize] = input_sample_r + self.feedback_ar * regen;
                self.a_jr[self.count_j as usize] = input_sample_r + self.feedback_br * regen;
                self.a_kr[self.count_k as usize] = input_sample_r + self.feedback_cr * regen;
                self.a_lr[self.count_l as usize] = input_sample_r + self.feedback_dr * regen;
                self.count_i += 1;
                if self.count_i < 0 || self.count_i > self.delay_i {
                    self.count_i = 0;
                }
                self.count_j += 1;
                if self.count_j < 0 || self.count_j > self.delay_j {
                    self.count_j = 0;
                }
                self.count_k += 1;
                if self.count_k < 0 || self.count_k > self.delay_k {
                    self.count_k = 0;
                }
                self.count_l += 1;
                if self.count_l < 0 || self.count_l > self.delay_l {
                    self.count_l = 0;
                }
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
                self.a_al[self.count_a as usize] = out_il - (out_jl + out_kl + out_ll);
                self.a_bl[self.count_b as usize] = out_jl - (out_il + out_kl + out_ll);
                self.a_cl[self.count_c as usize] = out_kl - (out_il + out_jl + out_ll);
                self.a_dl[self.count_d as usize] = out_ll - (out_il + out_jl + out_kl);
                self.a_ar[self.count_a as usize] = out_ir - (out_jr + out_kr + out_lr);
                self.a_br[self.count_b as usize] = out_jr - (out_ir + out_kr + out_lr);
                self.a_cr[self.count_c as usize] = out_kr - (out_ir + out_jr + out_lr);
                self.a_dr[self.count_d as usize] = out_lr - (out_ir + out_jr + out_kr);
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
                self.a_el[self.count_e as usize] = out_al - (out_bl + out_cl + out_dl);
                self.a_fl[self.count_f as usize] = out_bl - (out_al + out_cl + out_dl);
                self.a_gl[self.count_g as usize] = out_cl - (out_al + out_bl + out_dl);
                self.a_hl[self.count_h as usize] = out_dl - (out_al + out_bl + out_cl);
                self.a_er[self.count_e as usize] = out_ar - (out_br + out_cr + out_dr);
                self.a_fr[self.count_f as usize] = out_br - (out_ar + out_cr + out_dr);
                self.a_gr[self.count_g as usize] = out_cr - (out_ar + out_br + out_dr);
                self.a_hr[self.count_h as usize] = out_dr - (out_ar + out_br + out_cr);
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
                let out_el: f64 = self.a_el[(self.count_e
                    - (if self.count_e > self.delay_e {
                        self.delay_e + 1
                    } else {
                        0
                    })) as usize];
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
                let out_er: f64 = self.a_er[(self.count_e
                    - (if self.count_e > self.delay_e {
                        self.delay_e + 1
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
                self.feedback_al = out_el - (out_fl + out_gl + out_hl);
                self.feedback_bl = out_fl - (out_el + out_gl + out_hl);
                self.feedback_cl = out_gl - (out_el + out_fl + out_hl);
                self.feedback_dl = out_hl - (out_el + out_fl + out_gl);
                self.feedback_ar = out_er - (out_fr + out_gr + out_hr);
                self.feedback_br = out_fr - (out_er + out_gr + out_hr);
                self.feedback_cr = out_gr - (out_er + out_fr + out_hr);
                self.feedback_dr = out_hr - (out_er + out_fr + out_gr);
                input_sample_l = (out_el + out_fl + out_gl + out_hl) / 8.0;
                input_sample_r = (out_er + out_fr + out_gr + out_hr) / 8.0;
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
                let selector = cycle_end;
                let mut active = false;
                active |= selector == 4;
                if active {
                    self.last_ref_l[8] = input_sample_l;
                    input_sample_l = (input_sample_l + self.last_ref_l[7]) * 0.5;
                    self.last_ref_l[7] = self.last_ref_l[8];
                    self.last_ref_r[8] = input_sample_r;
                    input_sample_r = (input_sample_r + self.last_ref_r[7]) * 0.5;
                    self.last_ref_r[7] = self.last_ref_r[8];
                }
                active |= selector == 3;
                if active {
                    self.last_ref_l[8] = input_sample_l;
                    input_sample_l = (input_sample_l + self.last_ref_l[6]) * 0.5;
                    self.last_ref_l[6] = self.last_ref_l[8];
                    self.last_ref_r[8] = input_sample_r;
                    input_sample_r = (input_sample_r + self.last_ref_r[6]) * 0.5;
                    self.last_ref_r[6] = self.last_ref_r[8];
                }
                active |= selector == 2;
                if active {
                    self.last_ref_l[8] = input_sample_l;
                    input_sample_l = (input_sample_l + self.last_ref_l[5]) * 0.5;
                    self.last_ref_l[5] = self.last_ref_l[8];
                    self.last_ref_r[8] = input_sample_r;
                    input_sample_r = (input_sample_r + self.last_ref_r[5]) * 0.5;
                    self.last_ref_r[5] = self.last_ref_r[8];
                }
            }
            self.iir_bl = self.iir_bl * (1.0 - lowpass) + input_sample_l * lowpass;
            input_sample_l = self.iir_bl;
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
