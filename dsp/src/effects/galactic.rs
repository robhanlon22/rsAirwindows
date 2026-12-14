//! Galactic · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Galactic",
    "rsgala",
    &[
        Parameter::new("Replace", 0.5),
        Parameter::new("Brightness", 0.5),
        Parameter::new("Detune", 0.5),
        Parameter::new("Bigness", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    iir_al: f64,
    iir_bl: f64,
    a_il: Box<[f64]>,
    a_jl: Box<[f64]>,
    a_kl: Box<[f64]>,
    a_ll: Box<[f64]>,
    a_al: Box<[f64]>,
    a_bl: Box<[f64]>,
    a_cl: Box<[f64]>,
    a_dl: Box<[f64]>,
    a_el: Box<[f64]>,
    a_fl: Box<[f64]>,
    a_gl: Box<[f64]>,
    a_hl: Box<[f64]>,
    a_ml: Box<[f64]>,
    a_mr: Box<[f64]>,
    oldfpd: f64,
    feedback_al: f64,
    feedback_bl: f64,
    feedback_cl: f64,
    feedback_dl: f64,
    last_ref_l: [f64; 7],
    iir_ar: f64,
    iir_br: f64,
    a_ir: Box<[f64]>,
    a_jr: Box<[f64]>,
    a_kr: Box<[f64]>,
    a_lr: Box<[f64]>,
    a_ar: Box<[f64]>,
    a_br: Box<[f64]>,
    a_cr: Box<[f64]>,
    a_dr: Box<[f64]>,
    a_er: Box<[f64]>,
    a_fr: Box<[f64]>,
    a_gr: Box<[f64]>,
    a_hr: Box<[f64]>,
    feedback_ar: f64,
    feedback_br: f64,
    feedback_cr: f64,
    feedback_dr: f64,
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
    cycle: i32,
    vib_m: f64,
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
            iir_al: 0.0,
            iir_bl: 0.0,
            a_il: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_il), 0.0, 6480),
            a_jl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_jl), 0.0, 3660),
            a_kl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_kl), 0.0, 1720),
            a_ll: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ll), 0.0, 680),
            a_al: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_al), 0.0, 9700),
            a_bl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_bl), 0.0, 6000),
            a_cl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_cl), 0.0, 2320),
            a_dl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_dl), 0.0, 940),
            a_el: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_el), 0.0, 15220),
            a_fl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_fl), 0.0, 8460),
            a_gl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_gl), 0.0, 4540),
            a_hl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_hl), 0.0, 3200),
            a_ml: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ml), 0.0, 3111),
            a_mr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_mr), 0.0, 3111),
            oldfpd: 429496.7295,
            feedback_al: 0.0,
            feedback_bl: 0.0,
            feedback_cl: 0.0,
            feedback_dl: 0.0,
            last_ref_l: [0.0; 7],
            iir_ar: 0.0,
            iir_br: 0.0,
            a_ir: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ir), 0.0, 6480),
            a_jr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_jr), 0.0, 3660),
            a_kr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_kr), 0.0, 1720),
            a_lr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_lr), 0.0, 680),
            a_ar: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ar), 0.0, 9700),
            a_br: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_br), 0.0, 6000),
            a_cr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_cr), 0.0, 2320),
            a_dr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_dr), 0.0, 940),
            a_er: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_er), 0.0, 15220),
            a_fr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_fr), 0.0, 8460),
            a_gr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_gr), 0.0, 4540),
            a_hr: crate::buffer(old.map(|s| &mut s.a_hr), 0.0, 3200),
            feedback_ar: 0.0,
            feedback_br: 0.0,
            feedback_cr: 0.0,
            feedback_dr: 0.0,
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
            cycle: 0,
            vib_m: 3.0,
            noise: crate::noise::Stereo::default(),
        };
        {
            let mut count: i32 = 0;
            while count < 3110 {
                state.a_ml[count as usize] = {
                    state.a_mr[count as usize] = 0.0;
                    state.a_mr[count as usize]
                };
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
        let &[control_replace, control_brightness, control_detune, control_bigness, control_dry_wet] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let mut cycle_end: i32 = f64::floor(overallscale) as i32;
        cycle_end = cycle_end.clamp(1, 4);
        if self.cycle > cycle_end - 1 {
            self.cycle = cycle_end - 1;
        }
        let regen: f64 = 0.0625 + (1.0 - f64::from(control_replace)) * 0.0625;
        let attenuate: f64 = (1.0 - regen / 0.125) * 1.333;
        let lowpass: f64 = f64::powf(1.00001 - (1.0 - f64::from(control_brightness)), 2.0)
            / f64::sqrt(overallscale);
        let drift = f64::powf(f64::from(control_detune), 3.0) * 0.001;
        let size = f64::from(control_bigness) * 1.77 + 0.1;
        let wet: f64 = 1.0 - f64::powf(1.0 - f64::from(control_dry_wet), 3.0);
        self.delay_i = (3407.0 * size) as i32;
        self.delay_j = (1823.0 * size) as i32;
        self.delay_k = (859.0 * size) as i32;
        self.delay_l = (331.0 * size) as i32;
        self.delay_a = (4801.0 * size) as i32;
        self.delay_b = (2909.0 * size) as i32;
        self.delay_c = (1153.0 * size) as i32;
        self.delay_d = (461.0 * size) as i32;
        self.delay_e = (7607.0 * size) as i32;
        self.delay_f = (4217.0 * size) as i32;
        self.delay_g = (2269.0 * size) as i32;
        self.delay_h = (1597.0 * size) as i32;
        self.delay_m = 256;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            self.vib_m += self.oldfpd * drift;
            if self.vib_m > std::f64::consts::PI * 2.0 {
                self.vib_m = 0.0;
                self.oldfpd = 0.4294967295 + f64::from(self.noise.left) * 6.18e-11;
            }
            self.a_ml[self.count_m as usize] = input_sample_l * attenuate;
            self.a_mr[self.count_m as usize] = input_sample_r * attenuate;
            self.count_m += 1;
            if self.count_m < 0 || self.count_m > self.delay_m {
                self.count_m = 0;
            }
            let offset_ml: f64 = (f64::sin(self.vib_m) + 1.0) * 127.0;
            let offset_mr: f64 = (f64::sin(self.vib_m + std::f64::consts::PI / 2.0) + 1.0) * 127.0;
            let working_ml: i32 = (f64::from(self.count_m) + offset_ml) as i32;
            let working_mr: i32 = (f64::from(self.count_m) + offset_mr) as i32;
            let mut interpol_ml: f64 = self.a_ml[(working_ml
                - (if working_ml > self.delay_m {
                    self.delay_m + 1
                } else {
                    0
                })) as usize]
                * (1.0 - (offset_ml - f64::floor(offset_ml)));
            interpol_ml += self.a_ml[(working_ml + 1
                - (if working_ml + 1 > self.delay_m {
                    self.delay_m + 1
                } else {
                    0
                })) as usize]
                * (offset_ml - f64::floor(offset_ml));
            let mut interpol_mr: f64 = self.a_mr[(working_mr
                - (if working_mr > self.delay_m {
                    self.delay_m + 1
                } else {
                    0
                })) as usize]
                * (1.0 - (offset_mr - f64::floor(offset_mr)));
            interpol_mr += self.a_mr[(working_mr + 1
                - (if working_mr + 1 > self.delay_m {
                    self.delay_m + 1
                } else {
                    0
                })) as usize]
                * (offset_mr - f64::floor(offset_mr));
            input_sample_l = interpol_ml;
            input_sample_r = interpol_mr;
            self.iir_al = self.iir_al * (1.0 - lowpass) + input_sample_l * lowpass;
            input_sample_l = self.iir_al;
            self.iir_ar = self.iir_ar * (1.0 - lowpass) + input_sample_r * lowpass;
            input_sample_r = self.iir_ar;
            self.cycle += 1;
            if self.cycle == cycle_end {
                self.a_il[self.count_i as usize] = input_sample_l + self.feedback_ar * regen;
                self.a_jl[self.count_j as usize] = input_sample_l + self.feedback_br * regen;
                self.a_kl[self.count_k as usize] = input_sample_l + self.feedback_cr * regen;
                self.a_ll[self.count_l as usize] = input_sample_l + self.feedback_dr * regen;
                self.a_ir[self.count_i as usize] = input_sample_r + self.feedback_al * regen;
                self.a_jr[self.count_j as usize] = input_sample_r + self.feedback_bl * regen;
                self.a_kr[self.count_k as usize] = input_sample_r + self.feedback_cl * regen;
                self.a_lr[self.count_l as usize] = input_sample_r + self.feedback_dl * regen;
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
            self.iir_bl = self.iir_bl * (1.0 - lowpass) + input_sample_l * lowpass;
            input_sample_l = self.iir_bl;
            self.iir_br = self.iir_br * (1.0 - lowpass) + input_sample_r * lowpass;
            input_sample_r = self.iir_br;
            if wet < 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
