//! CansAW · Airwindows (MIT)
use crate::{Descriptor, Kernel, Menu, Parameter};

const MODES: Menu = Menu::new(&["Bypass", "UpFront", "SitBack", "Hallway"]);

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "CansAW",
    "rscant",
    &[Parameter::new("seatPos", 0.2).menu(MODES)],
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
#[derive(Debug)]
struct State {
    a_al: Box<[f64]>,
    a_bl: Box<[f64]>,
    a_cl: Box<[f64]>,
    a_dl: [f64; 41],
    a_el: Box<[f64]>,
    a_fl: Box<[f64]>,
    a_gl: Box<[f64]>,
    a_hl: Box<[f64]>,
    a_il: [f64; 28],
    a_jl: Box<[f64]>,
    a_kl: Box<[f64]>,
    a_ll: Box<[f64]>,
    a_ml: [f64; 17],
    a_nl: Box<[f64]>,
    a_ol: [f64; 70],
    a_pl: Box<[f64]>,
    a_ar: Box<[f64]>,
    a_br: Box<[f64]>,
    a_cr: Box<[f64]>,
    a_dr: [f64; 41],
    a_er: Box<[f64]>,
    a_fr: Box<[f64]>,
    a_gr: Box<[f64]>,
    a_hr: Box<[f64]>,
    a_ir: [f64; 28],
    a_jr: Box<[f64]>,
    a_kr: Box<[f64]>,
    a_lr: Box<[f64]>,
    a_mr: [f64; 17],
    a_nr: Box<[f64]>,
    a_or: [f64; 70],
    a_pr: Box<[f64]>,
    feedback_al: f64,
    feedback_bl: f64,
    feedback_cl: f64,
    feedback_dl: f64,
    feedback_ar: f64,
    feedback_br: f64,
    feedback_cr: f64,
    feedback_dr: f64,
    iir_in_l: f64,
    iir_fal: f64,
    iir_fbl: f64,
    iir_fcl: f64,
    iir_fdl: f64,
    iir_out_l: f64,
    iir_in_r: f64,
    iir_far: f64,
    iir_fbr: f64,
    iir_fcr: f64,
    iir_fdr: f64,
    iir_out_r: f64,
    count_a: i32,
    count_b: i32,
    count_c: i32,
    count_d: i32,
    count_e: i32,
    count_f: i32,
    count_g: i32,
    count_h: i32,
    count_i: i32,
    count_j: i32,
    count_k: i32,
    count_l: i32,
    count_m: i32,
    count_n: i32,
    count_o: i32,
    count_p: i32,
    short_a: i32,
    short_b: i32,
    short_c: i32,
    short_d: i32,
    short_e: i32,
    short_f: i32,
    short_g: i32,
    short_h: i32,
    short_i: i32,
    short_j: i32,
    short_k: i32,
    short_l: i32,
    short_m: i32,
    short_n: i32,
    short_o: i32,
    short_p: i32,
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
            a_al: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_al), 0.0, 198),
            a_bl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_bl), 0.0, 469),
            a_cl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_cl), 0.0, 427),
            a_dl: [0.0; 41],
            a_el: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_el), 0.0, 171),
            a_fl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_fl), 0.0, 432),
            a_gl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_gl), 0.0, 167),
            a_hl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_hl), 0.0, 481),
            a_il: [0.0; 28],
            a_jl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_jl), 0.0, 350),
            a_kl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_kl), 0.0, 303),
            a_ll: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ll), 0.0, 301),
            a_ml: [0.0; 17],
            a_nl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_nl), 0.0, 994),
            a_ol: [0.0; 70],
            a_pl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_pl), 0.0, 489),
            a_ar: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ar), 0.0, 198),
            a_br: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_br), 0.0, 469),
            a_cr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_cr), 0.0, 427),
            a_dr: [0.0; 41],
            a_er: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_er), 0.0, 171),
            a_fr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_fr), 0.0, 432),
            a_gr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_gr), 0.0, 167),
            a_hr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_hr), 0.0, 481),
            a_ir: [0.0; 28],
            a_jr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_jr), 0.0, 350),
            a_kr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_kr), 0.0, 303),
            a_lr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_lr), 0.0, 301),
            a_mr: [0.0; 17],
            a_nr: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_nr), 0.0, 994),
            a_or: [0.0; 70],
            a_pr: crate::buffer(old.map(|s| &mut s.a_pr), 0.0, 489),
            feedback_al: 0.0,
            feedback_bl: 0.0,
            feedback_cl: 0.0,
            feedback_dl: 0.0,
            feedback_ar: 0.0,
            feedback_br: 0.0,
            feedback_cr: 0.0,
            feedback_dr: 0.0,
            iir_in_l: 0.0,
            iir_fal: 0.0,
            iir_fbl: 0.0,
            iir_fcl: 0.0,
            iir_fdl: 0.0,
            iir_out_l: 0.0,
            iir_in_r: 0.0,
            iir_far: 0.0,
            iir_fbr: 0.0,
            iir_fcr: 0.0,
            iir_fdr: 0.0,
            iir_out_r: 0.0,
            count_a: 1,
            count_b: 1,
            count_c: 1,
            count_d: 1,
            count_e: 1,
            count_f: 1,
            count_g: 1,
            count_h: 1,
            count_i: 1,
            count_j: 1,
            count_k: 1,
            count_l: 1,
            count_m: 1,
            count_n: 1,
            count_o: 1,
            count_p: 1,
            short_a: 192,
            short_b: 463,
            short_c: 420,
            short_d: 34,
            short_e: 161,
            short_f: 426,
            short_g: 160,
            short_h: 474,
            short_i: 21,
            short_j: 343,
            short_k: 296,
            short_l: 294,
            short_m: 11,
            short_n: 987,
            short_o: 64,
            short_p: 482,
            bez: [0.0; 13],
            noise: crate::noise::Stereo::default(),
        };
        state.bez[BEZ_CYCLE] = 1.0;
        state
    }
}

impl Kernel<1> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_seat_pos] = params;
        let overallscale = crate::math::scale(sample_rate);
        let room_pos = MODES.index(control_seat_pos);
        let mut derez: f64 = 1.0 / overallscale;
        derez = 1.0 / f64::from((1.0 / derez) as i32);
        let param_c: f64;
        let param_d: f64;
        let param_e: f64;
        match room_pos {
            0 => {
                param_c = 0.538307;
                param_d = 0.183726;
                param_e = 0.0;
            }
            1 => {
                param_c = 0.538307;
                param_d = 0.183726;
                param_e = 0.31938;
            }
            2 => {
                param_c = 0.640114;
                param_d = 0.366477;
                param_e = 0.395308;
            }
            _ => {
                param_c = 0.308438;
                param_d = 0.318292;
                param_e = 0.853204;
            }
        }
        let diffuse: i32 = (f64::powf(0.89402, 1.618033988749895) * 16.0) as i32;
        let iir_amt: f64 = 1.0 - f64::powf(1.0 - param_c, 1.618033988749895);
        let iir_ext: f64 = iir_amt / overallscale;
        let crossfade: f64 = 1.0 - f64::powf(1.0 - param_d, 1.618033988749895);
        let wet = f64::powf(param_e, 1.618033988749895);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            self.iir_in_l = input_sample_l * iir_ext + self.iir_in_l * (1.0 - iir_ext);
            input_sample_l = self.iir_in_l;
            self.iir_in_r = input_sample_r * iir_ext + self.iir_in_r * (1.0 - iir_ext);
            input_sample_r = self.iir_in_r;
            self.bez[BEZ_CYCLE] += derez;
            self.bez[BEZ_SAMP_L] += (input_sample_l + self.bez[BEZ_IN_L]) * derez;
            self.bez[BEZ_SAMP_R] += (input_sample_r + self.bez[BEZ_IN_R]) * derez;
            self.bez[BEZ_IN_L] = input_sample_l;
            self.bez[BEZ_IN_R] = input_sample_r;
            if self.bez[BEZ_CYCLE] > 1.0 {
                self.bez[BEZ_CYCLE] = 0.0;
                self.iir_fal = self.feedback_al * iir_amt + self.iir_fal * (1.0 - iir_amt);
                self.feedback_al = self.iir_fal;
                self.iir_far = self.feedback_ar * iir_amt + self.iir_far * (1.0 - iir_amt);
                self.feedback_ar = self.iir_far;
                self.iir_fbl = self.feedback_bl * iir_amt + self.iir_fbl * (1.0 - iir_amt);
                self.feedback_bl = self.iir_fbl;
                self.iir_fbr = self.feedback_br * iir_amt + self.iir_fbr * (1.0 - iir_amt);
                self.feedback_br = self.iir_fbr;
                self.iir_fcl = self.feedback_cl * iir_amt + self.iir_fcl * (1.0 - iir_amt);
                self.feedback_cl = self.iir_fcl;
                self.iir_fcr = self.feedback_cr * iir_amt + self.iir_fcr * (1.0 - iir_amt);
                self.feedback_cr = self.iir_fcr;
                self.iir_fdl = self.feedback_dl * iir_amt + self.iir_fdl * (1.0 - iir_amt);
                self.feedback_dl = self.iir_fdl;
                self.iir_fdr = self.feedback_dr * iir_amt + self.iir_fdr * (1.0 - iir_amt);
                self.feedback_dr = self.iir_fdr;
                let mut out_al: f64;
                let mut out_bl: f64;
                let mut out_cl: f64;
                let mut out_dl: f64;
                let mut out_ar: f64;
                let mut out_br: f64;
                let mut out_cr: f64;
                let mut out_dr: f64;
                if diffuse < 4 {
                    self.a_al[self.count_a as usize] =
                        self.bez[BEZ_SAMP_L] + self.feedback_al * 0.03125;
                    self.a_ar[self.count_a as usize] =
                        self.bez[BEZ_SAMP_R] + self.feedback_ar * 0.03125;
                    self.count_a += 1;
                    if self.count_a < 0 || self.count_a > self.short_a {
                        self.count_a = 0;
                    }
                    out_al = self.a_al[(self.count_a
                        - (if self.count_a > self.short_a {
                            self.short_a + 1
                        } else {
                            0
                        })) as usize];
                    out_ar = self.a_ar[(self.count_a
                        - (if self.count_a > self.short_a {
                            self.short_a + 1
                        } else {
                            0
                        })) as usize];
                } else {
                    out_al = self.bez[BEZ_SAMP_L]
                        - self.a_al[(self.count_a + 1
                            - (if self.count_a + 1 > self.short_a {
                                self.short_a + 1
                            } else {
                                0
                            })) as usize]
                            * 0.6180339887498949
                        + self.feedback_al * 0.03125;
                    self.a_al[self.count_a as usize] = out_al;
                    out_al *= 0.6180339887498949;
                    out_ar = self.bez[BEZ_SAMP_R]
                        - self.a_ar[(self.count_a + 1
                            - (if self.count_a + 1 > self.short_a {
                                self.short_a + 1
                            } else {
                                0
                            })) as usize]
                            * 0.6180339887498949
                        + self.feedback_ar * 0.03125;
                    self.a_ar[self.count_a as usize] = out_ar;
                    out_ar *= 0.6180339887498949;
                    self.count_a += 1;
                    if self.count_a < 0 || self.count_a > self.short_a {
                        self.count_a = 0;
                    }
                    out_al += self.a_al[(self.count_a
                        - (if self.count_a > self.short_a {
                            self.short_a + 1
                        } else {
                            0
                        })) as usize];
                    out_ar += self.a_ar[(self.count_a
                        - (if self.count_a > self.short_a {
                            self.short_a + 1
                        } else {
                            0
                        })) as usize];
                }
                if diffuse < 12 {
                    self.a_bl[self.count_b as usize] =
                        self.bez[BEZ_SAMP_L] + self.feedback_bl * 0.03125;
                    self.a_br[self.count_b as usize] =
                        self.bez[BEZ_SAMP_R] + self.feedback_br * 0.03125;
                    self.count_b += 1;
                    if self.count_b < 0 || self.count_b > self.short_b {
                        self.count_b = 0;
                    }
                    out_bl = self.a_bl[(self.count_b
                        - (if self.count_b > self.short_b {
                            self.short_b + 1
                        } else {
                            0
                        })) as usize];
                    out_br = self.a_br[(self.count_b
                        - (if self.count_b > self.short_b {
                            self.short_b + 1
                        } else {
                            0
                        })) as usize];
                } else {
                    out_bl = self.bez[BEZ_SAMP_L]
                        - self.a_bl[(self.count_b + 1
                            - (if self.count_b + 1 > self.short_b {
                                self.short_b + 1
                            } else {
                                0
                            })) as usize]
                            * 0.6180339887498949
                        + self.feedback_bl * 0.03125;
                    self.a_bl[self.count_b as usize] = out_bl;
                    out_bl *= 0.6180339887498949;
                    out_br = self.bez[BEZ_SAMP_R]
                        - self.a_br[(self.count_b + 1
                            - (if self.count_b + 1 > self.short_b {
                                self.short_b + 1
                            } else {
                                0
                            })) as usize]
                            * 0.6180339887498949
                        + self.feedback_br * 0.03125;
                    self.a_br[self.count_b as usize] = out_br;
                    out_br *= 0.6180339887498949;
                    self.count_b += 1;
                    if self.count_b < 0 || self.count_b > self.short_b {
                        self.count_b = 0;
                    }
                    out_bl += self.a_bl[(self.count_b
                        - (if self.count_b > self.short_b {
                            self.short_b + 1
                        } else {
                            0
                        })) as usize];
                    out_br += self.a_br[(self.count_b
                        - (if self.count_b > self.short_b {
                            self.short_b + 1
                        } else {
                            0
                        })) as usize];
                }
                if diffuse < 10 {
                    self.a_cl[self.count_c as usize] =
                        self.bez[BEZ_SAMP_L] + self.feedback_cl * 0.03125;
                    self.a_cr[self.count_c as usize] =
                        self.bez[BEZ_SAMP_R] + self.feedback_cr * 0.03125;
                    self.count_c += 1;
                    if self.count_c < 0 || self.count_c > self.short_c {
                        self.count_c = 0;
                    }
                    out_cl = self.a_cl[(self.count_c
                        - (if self.count_c > self.short_c {
                            self.short_c + 1
                        } else {
                            0
                        })) as usize];
                    out_cr = self.a_cr[(self.count_c
                        - (if self.count_c > self.short_c {
                            self.short_c + 1
                        } else {
                            0
                        })) as usize];
                } else {
                    out_cl = self.bez[BEZ_SAMP_L]
                        - self.a_cl[(self.count_c + 1
                            - (if self.count_c + 1 > self.short_c {
                                self.short_c + 1
                            } else {
                                0
                            })) as usize]
                            * 0.6180339887498949
                        + self.feedback_cl * 0.03125;
                    self.a_cl[self.count_c as usize] = out_cl;
                    out_cl *= 0.6180339887498949;
                    out_cr = self.bez[BEZ_SAMP_R]
                        - self.a_cr[(self.count_c + 1
                            - (if self.count_c + 1 > self.short_c {
                                self.short_c + 1
                            } else {
                                0
                            })) as usize]
                            * 0.6180339887498949
                        + self.feedback_cr * 0.03125;
                    self.a_cr[self.count_c as usize] = out_cr;
                    out_cr *= 0.6180339887498949;
                    self.count_c += 1;
                    if self.count_c < 0 || self.count_c > self.short_c {
                        self.count_c = 0;
                    }
                    out_cl += self.a_cl[(self.count_c
                        - (if self.count_c > self.short_c {
                            self.short_c + 1
                        } else {
                            0
                        })) as usize];
                    out_cr += self.a_cr[(self.count_c
                        - (if self.count_c > self.short_c {
                            self.short_c + 1
                        } else {
                            0
                        })) as usize];
                }
                if diffuse < 6 {
                    self.a_dl[self.count_d as usize] =
                        self.bez[BEZ_SAMP_L] + self.feedback_dl * 0.03125;
                    self.a_dr[self.count_d as usize] =
                        self.bez[BEZ_SAMP_R] + self.feedback_dr * 0.03125;
                    self.count_d += 1;
                    if self.count_d < 0 || self.count_d > self.short_d {
                        self.count_d = 0;
                    }
                    out_dl = self.a_dl[(self.count_d
                        - (if self.count_d > self.short_d {
                            self.short_d + 1
                        } else {
                            0
                        })) as usize];
                    out_dr = self.a_dr[(self.count_d
                        - (if self.count_d > self.short_d {
                            self.short_d + 1
                        } else {
                            0
                        })) as usize];
                } else {
                    out_dl = self.bez[BEZ_SAMP_L]
                        - self.a_dl[(self.count_d + 1
                            - (if self.count_d + 1 > self.short_d {
                                self.short_d + 1
                            } else {
                                0
                            })) as usize]
                            * 0.6180339887498949
                        + self.feedback_dl * 0.03125;
                    self.a_dl[self.count_d as usize] = out_dl;
                    out_dl *= 0.6180339887498949;
                    out_dr = self.bez[BEZ_SAMP_R]
                        - self.a_dr[(self.count_d + 1
                            - (if self.count_d + 1 > self.short_d {
                                self.short_d + 1
                            } else {
                                0
                            })) as usize]
                            * 0.6180339887498949
                        + self.feedback_dr * 0.03125;
                    self.a_dr[self.count_d as usize] = out_dr;
                    out_dr *= 0.6180339887498949;
                    self.count_d += 1;
                    if self.count_d < 0 || self.count_d > self.short_d {
                        self.count_d = 0;
                    }
                    out_dl += self.a_dl[(self.count_d
                        - (if self.count_d > self.short_d {
                            self.short_d + 1
                        } else {
                            0
                        })) as usize];
                    out_dr += self.a_dr[(self.count_d
                        - (if self.count_d > self.short_d {
                            self.short_d + 1
                        } else {
                            0
                        })) as usize];
                }
                let mut out_el: f64;
                let mut out_fl: f64;
                let mut out_gl: f64;
                let mut out_hl: f64;
                let mut out_er: f64;
                let mut out_fr: f64;
                let mut out_gr: f64;
                let mut out_hr: f64;
                if diffuse < 3 {
                    self.a_el[self.count_e as usize] = out_al - (out_bl + out_cl + out_dl);
                    self.a_er[self.count_e as usize] = out_ar - (out_br + out_cr + out_dr);
                    self.count_e += 1;
                    if self.count_e < 0 || self.count_e > self.short_e {
                        self.count_e = 0;
                    }
                    out_el = self.a_el[(self.count_e
                        - (if self.count_e > self.short_e {
                            self.short_e + 1
                        } else {
                            0
                        })) as usize];
                    out_er = self.a_er[(self.count_e
                        - (if self.count_e > self.short_e {
                            self.short_e + 1
                        } else {
                            0
                        })) as usize];
                } else {
                    out_el = out_al
                        - (out_bl + out_cl + out_dl)
                        - self.a_el[(self.count_e + 1
                            - (if self.count_e + 1 > self.short_e {
                                self.short_e + 1
                            } else {
                                0
                            })) as usize]
                            * 0.6180339887498949;
                    self.a_el[self.count_e as usize] = out_el;
                    out_el *= 0.6180339887498949;
                    out_er = out_ar
                        - (out_br + out_cr + out_dr)
                        - self.a_er[(self.count_e + 1
                            - (if self.count_e + 1 > self.short_e {
                                self.short_e + 1
                            } else {
                                0
                            })) as usize]
                            * 0.6180339887498949;
                    self.a_er[self.count_e as usize] = out_er;
                    out_er *= 0.6180339887498949;
                    self.count_e += 1;
                    if self.count_e < 0 || self.count_e > self.short_e {
                        self.count_e = 0;
                    }
                    out_el += self.a_el[(self.count_e
                        - (if self.count_e > self.short_e {
                            self.short_e + 1
                        } else {
                            0
                        })) as usize];
                    out_er += self.a_er[(self.count_e
                        - (if self.count_e > self.short_e {
                            self.short_e + 1
                        } else {
                            0
                        })) as usize];
                }
                if diffuse < 8 {
                    self.a_fl[self.count_f as usize] = out_bl - (out_al + out_cl + out_dl);
                    self.a_fr[self.count_f as usize] = out_br - (out_ar + out_cr + out_dr);
                    self.count_f += 1;
                    if self.count_f < 0 || self.count_f > self.short_f {
                        self.count_f = 0;
                    }
                    out_fl = self.a_fl[(self.count_f
                        - (if self.count_f > self.short_f {
                            self.short_f + 1
                        } else {
                            0
                        })) as usize];
                    out_fr = self.a_fr[(self.count_f
                        - (if self.count_f > self.short_f {
                            self.short_f + 1
                        } else {
                            0
                        })) as usize];
                } else {
                    out_fl = out_bl
                        - (out_al + out_cl + out_dl)
                        - self.a_fl[(self.count_f + 1
                            - (if self.count_f + 1 > self.short_f {
                                self.short_f + 1
                            } else {
                                0
                            })) as usize]
                            * 0.6180339887498949;
                    self.a_fl[self.count_f as usize] = out_fl;
                    out_fl *= 0.6180339887498949;
                    out_fr = out_br
                        - (out_ar + out_cr + out_dr)
                        - self.a_fr[(self.count_f + 1
                            - (if self.count_f + 1 > self.short_f {
                                self.short_f + 1
                            } else {
                                0
                            })) as usize]
                            * 0.6180339887498949;
                    self.a_fr[self.count_f as usize] = out_fr;
                    out_fr *= 0.6180339887498949;
                    self.count_f += 1;
                    if self.count_f < 0 || self.count_f > self.short_f {
                        self.count_f = 0;
                    }
                    out_fl += self.a_fl[(self.count_f
                        - (if self.count_f > self.short_f {
                            self.short_f + 1
                        } else {
                            0
                        })) as usize];
                    out_fr += self.a_fr[(self.count_f
                        - (if self.count_f > self.short_f {
                            self.short_f + 1
                        } else {
                            0
                        })) as usize];
                }
                if diffuse < 5 {
                    self.a_gl[self.count_g as usize] = out_cl - (out_al + out_bl + out_dl);
                    self.a_gr[self.count_g as usize] = out_cr - (out_ar + out_br + out_dr);
                    self.count_g += 1;
                    if self.count_g < 0 || self.count_g > self.short_g {
                        self.count_g = 0;
                    }
                    out_gl = self.a_gl[(self.count_g
                        - (if self.count_g > self.short_g {
                            self.short_g + 1
                        } else {
                            0
                        })) as usize];
                    out_gr = self.a_gr[(self.count_g
                        - (if self.count_g > self.short_g {
                            self.short_g + 1
                        } else {
                            0
                        })) as usize];
                } else {
                    out_gl = out_cl
                        - (out_al + out_bl + out_dl)
                        - self.a_gl[(self.count_g + 1
                            - (if self.count_g + 1 > self.short_g {
                                self.short_g + 1
                            } else {
                                0
                            })) as usize]
                            * 0.6180339887498949;
                    self.a_gl[self.count_g as usize] = out_gl;
                    out_gl *= 0.6180339887498949;
                    out_gr = out_cr
                        - (out_ar + out_br + out_dr)
                        - self.a_gr[(self.count_g + 1
                            - (if self.count_g + 1 > self.short_g {
                                self.short_g + 1
                            } else {
                                0
                            })) as usize]
                            * 0.6180339887498949;
                    self.a_gr[self.count_g as usize] = out_gr;
                    out_gr *= 0.6180339887498949;
                    self.count_g += 1;
                    if self.count_g < 0 || self.count_g > self.short_g {
                        self.count_g = 0;
                    }
                    out_gl += self.a_gl[(self.count_g
                        - (if self.count_g > self.short_g {
                            self.short_g + 1
                        } else {
                            0
                        })) as usize];
                    out_gr += self.a_gr[(self.count_g
                        - (if self.count_g > self.short_g {
                            self.short_g + 1
                        } else {
                            0
                        })) as usize];
                }
                if diffuse < 11 {
                    self.a_hl[self.count_h as usize] = out_dl - (out_al + out_bl + out_cl);
                    self.a_hr[self.count_h as usize] = out_dr - (out_ar + out_br + out_cr);
                    self.count_h += 1;
                    if self.count_h < 0 || self.count_h > self.short_h {
                        self.count_h = 0;
                    }
                    out_hl = self.a_hl[(self.count_h
                        - (if self.count_h > self.short_h {
                            self.short_h + 1
                        } else {
                            0
                        })) as usize];
                    out_hr = self.a_hr[(self.count_h
                        - (if self.count_h > self.short_h {
                            self.short_h + 1
                        } else {
                            0
                        })) as usize];
                } else {
                    out_hl = out_dl
                        - (out_al + out_bl + out_cl)
                        - self.a_hl[(self.count_h + 1
                            - (if self.count_h + 1 > self.short_h {
                                self.short_h + 1
                            } else {
                                0
                            })) as usize]
                            * 0.6180339887498949;
                    self.a_hl[self.count_h as usize] = out_hl;
                    out_hl *= 0.6180339887498949;
                    out_hr = out_dr
                        - (out_ar + out_br + out_cr)
                        - self.a_hr[(self.count_h + 1
                            - (if self.count_h + 1 > self.short_h {
                                self.short_h + 1
                            } else {
                                0
                            })) as usize]
                            * 0.6180339887498949;
                    self.a_hr[self.count_h as usize] = out_hr;
                    out_hr *= 0.6180339887498949;
                    self.count_h += 1;
                    if self.count_h < 0 || self.count_h > self.short_h {
                        self.count_h = 0;
                    }
                    out_hl += self.a_hl[(self.count_h
                        - (if self.count_h > self.short_h {
                            self.short_h + 1
                        } else {
                            0
                        })) as usize];
                    out_hr += self.a_hr[(self.count_h
                        - (if self.count_h > self.short_h {
                            self.short_h + 1
                        } else {
                            0
                        })) as usize];
                }
                let mut out_il: f64;
                let mut out_jl: f64;
                let mut out_kl: f64;
                let mut out_ll: f64;
                let mut out_ir: f64;
                let mut out_jr: f64;
                let mut out_kr: f64;
                let mut out_lr: f64;
                if diffuse < 2 {
                    self.a_il[self.count_i as usize] = out_el - (out_fl + out_gl + out_hl);
                    self.a_ir[self.count_i as usize] = out_er - (out_fr + out_gr + out_hr);
                    self.count_i += 1;
                    if self.count_i < 0 || self.count_i > self.short_i {
                        self.count_i = 0;
                    }
                    out_il = self.a_il[(self.count_i
                        - (if self.count_i > self.short_i {
                            self.short_i + 1
                        } else {
                            0
                        })) as usize];
                    out_ir = self.a_ir[(self.count_i
                        - (if self.count_i > self.short_i {
                            self.short_i + 1
                        } else {
                            0
                        })) as usize];
                } else {
                    out_il = out_el
                        - (out_fl + out_gl + out_hl)
                        - self.a_il[(self.count_i + 1
                            - (if self.count_i + 1 > self.short_i {
                                self.short_i + 1
                            } else {
                                0
                            })) as usize]
                            * 0.6180339887498949;
                    self.a_il[self.count_i as usize] = out_il;
                    out_il *= 0.6180339887498949;
                    out_ir = out_er
                        - (out_fr + out_gr + out_hr)
                        - self.a_ir[(self.count_i + 1
                            - (if self.count_i + 1 > self.short_i {
                                self.short_i + 1
                            } else {
                                0
                            })) as usize]
                            * 0.6180339887498949;
                    self.a_ir[self.count_i as usize] = out_ir;
                    out_ir *= 0.6180339887498949;
                    self.count_i += 1;
                    if self.count_i < 0 || self.count_i > self.short_i {
                        self.count_i = 0;
                    }
                    out_il += self.a_il[(self.count_i
                        - (if self.count_i > self.short_i {
                            self.short_i + 1
                        } else {
                            0
                        })) as usize];
                    out_ir += self.a_ir[(self.count_i
                        - (if self.count_i > self.short_i {
                            self.short_i + 1
                        } else {
                            0
                        })) as usize];
                }
                if diffuse < 14 {
                    self.a_jl[self.count_j as usize] = out_fl - (out_el + out_gl + out_hl);
                    self.a_jr[self.count_j as usize] = out_fr - (out_er + out_gr + out_hr);
                    self.count_j += 1;
                    if self.count_j < 0 || self.count_j > self.short_j {
                        self.count_j = 0;
                    }
                    out_jl = self.a_jl[(self.count_j
                        - (if self.count_j > self.short_j {
                            self.short_j + 1
                        } else {
                            0
                        })) as usize];
                    out_jr = self.a_jr[(self.count_j
                        - (if self.count_j > self.short_j {
                            self.short_j + 1
                        } else {
                            0
                        })) as usize];
                } else {
                    out_jl = out_fl
                        - (out_el + out_gl + out_hl)
                        - self.a_jl[(self.count_j + 1
                            - (if self.count_j + 1 > self.short_j {
                                self.short_j + 1
                            } else {
                                0
                            })) as usize]
                            * 0.6180339887498949;
                    self.a_jl[self.count_j as usize] = out_jl;
                    out_jl *= 0.6180339887498949;
                    out_jr = out_fr
                        - (out_er + out_gr + out_hr)
                        - self.a_jr[(self.count_j + 1
                            - (if self.count_j + 1 > self.short_j {
                                self.short_j + 1
                            } else {
                                0
                            })) as usize]
                            * 0.6180339887498949;
                    self.a_jr[self.count_j as usize] = out_jr;
                    out_jr *= 0.6180339887498949;
                    self.count_j += 1;
                    if self.count_j < 0 || self.count_j > self.short_j {
                        self.count_j = 0;
                    }
                    out_jl += self.a_jl[(self.count_j
                        - (if self.count_j > self.short_j {
                            self.short_j + 1
                        } else {
                            0
                        })) as usize];
                    out_jr += self.a_jr[(self.count_j
                        - (if self.count_j > self.short_j {
                            self.short_j + 1
                        } else {
                            0
                        })) as usize];
                }
                if diffuse < 13 {
                    self.a_kl[self.count_k as usize] = out_gl - (out_el + out_fl + out_hl);
                    self.a_kr[self.count_k as usize] = out_gr - (out_er + out_fr + out_hr);
                    self.count_k += 1;
                    if self.count_k < 0 || self.count_k > self.short_k {
                        self.count_k = 0;
                    }
                    out_kl = self.a_kl[(self.count_k
                        - (if self.count_k > self.short_k {
                            self.short_k + 1
                        } else {
                            0
                        })) as usize];
                    out_kr = self.a_kr[(self.count_k
                        - (if self.count_k > self.short_k {
                            self.short_k + 1
                        } else {
                            0
                        })) as usize];
                } else {
                    out_kl = out_gl
                        - (out_el + out_fl + out_hl)
                        - self.a_kl[(self.count_k + 1
                            - (if self.count_k + 1 > self.short_k {
                                self.short_k + 1
                            } else {
                                0
                            })) as usize]
                            * 0.6180339887498949;
                    self.a_kl[self.count_k as usize] = out_kl;
                    out_kl *= 0.6180339887498949;
                    out_kr = out_gr
                        - (out_er + out_fr + out_hr)
                        - self.a_kr[(self.count_k + 1
                            - (if self.count_k + 1 > self.short_k {
                                self.short_k + 1
                            } else {
                                0
                            })) as usize]
                            * 0.6180339887498949;
                    self.a_kr[self.count_k as usize] = out_kr;
                    out_kr *= 0.6180339887498949;
                    self.count_k += 1;
                    if self.count_k < 0 || self.count_k > self.short_k {
                        self.count_k = 0;
                    }
                    out_kl += self.a_kl[(self.count_k
                        - (if self.count_k > self.short_k {
                            self.short_k + 1
                        } else {
                            0
                        })) as usize];
                    out_kr += self.a_kr[(self.count_k
                        - (if self.count_k > self.short_k {
                            self.short_k + 1
                        } else {
                            0
                        })) as usize];
                }
                if diffuse < 7 {
                    self.a_ll[self.count_l as usize] = out_hl - (out_el + out_fl + out_gl);
                    self.a_lr[self.count_l as usize] = out_hr - (out_er + out_fr + out_gr);
                    self.count_l += 1;
                    if self.count_l < 0 || self.count_l > self.short_l {
                        self.count_l = 0;
                    }
                    out_ll = self.a_ll[(self.count_l
                        - (if self.count_l > self.short_l {
                            self.short_l + 1
                        } else {
                            0
                        })) as usize];
                    out_lr = self.a_lr[(self.count_l
                        - (if self.count_l > self.short_l {
                            self.short_l + 1
                        } else {
                            0
                        })) as usize];
                } else {
                    out_ll = out_hl
                        - (out_el + out_fl + out_gl)
                        - self.a_ll[(self.count_l + 1
                            - (if self.count_l + 1 > self.short_l {
                                self.short_l + 1
                            } else {
                                0
                            })) as usize]
                            * 0.6180339887498949;
                    self.a_ll[self.count_l as usize] = out_ll;
                    out_ll *= 0.6180339887498949;
                    out_lr = out_hr
                        - (out_er + out_fr + out_gr)
                        - self.a_lr[(self.count_l + 1
                            - (if self.count_l + 1 > self.short_l {
                                self.short_l + 1
                            } else {
                                0
                            })) as usize]
                            * 0.6180339887498949;
                    self.a_lr[self.count_l as usize] = out_lr;
                    out_lr *= 0.6180339887498949;
                    self.count_l += 1;
                    if self.count_l < 0 || self.count_l > self.short_l {
                        self.count_l = 0;
                    }
                    out_ll += self.a_ll[(self.count_l
                        - (if self.count_l > self.short_l {
                            self.short_l + 1
                        } else {
                            0
                        })) as usize];
                    out_lr += self.a_lr[(self.count_l
                        - (if self.count_l > self.short_l {
                            self.short_l + 1
                        } else {
                            0
                        })) as usize];
                }
                let mut out_ml: f64;
                let mut out_nl: f64;
                let mut out_ol: f64;
                let mut out_pl: f64;
                let mut out_mr: f64;
                let mut out_nr: f64;
                let mut out_or: f64;
                let mut out_pr: f64;
                if diffuse < 0 {
                    self.a_ml[self.count_m as usize] = out_il - (out_jl + out_kl + out_ll);
                    self.a_mr[self.count_m as usize] = out_ir - (out_jr + out_kr + out_lr);
                    self.count_m += 1;
                    if self.count_m < 0 || self.count_m > self.short_m {
                        self.count_m = 0;
                    }
                    out_ml = self.a_ml[(self.count_m
                        - (if self.count_m > self.short_m {
                            self.short_m + 1
                        } else {
                            0
                        })) as usize];
                    out_mr = self.a_mr[(self.count_m
                        - (if self.count_m > self.short_m {
                            self.short_m + 1
                        } else {
                            0
                        })) as usize];
                } else {
                    out_ml = out_il
                        - (out_jl + out_kl + out_ll)
                        - self.a_ml[(self.count_m + 1
                            - (if self.count_m + 1 > self.short_m {
                                self.short_m + 1
                            } else {
                                0
                            })) as usize]
                            * 0.6180339887498949;
                    self.a_ml[self.count_m as usize] = out_ml;
                    out_ml *= 0.6180339887498949;
                    out_mr = out_ir
                        - (out_jr + out_kr + out_lr)
                        - self.a_mr[(self.count_m + 1
                            - (if self.count_m + 1 > self.short_m {
                                self.short_m + 1
                            } else {
                                0
                            })) as usize]
                            * 0.6180339887498949;
                    self.a_mr[self.count_m as usize] = out_mr;
                    out_mr *= 0.6180339887498949;
                    self.count_m += 1;
                    if self.count_m < 0 || self.count_m > self.short_m {
                        self.count_m = 0;
                    }
                    out_ml += self.a_ml[(self.count_m
                        - (if self.count_m > self.short_m {
                            self.short_m + 1
                        } else {
                            0
                        })) as usize];
                    out_mr += self.a_mr[(self.count_m
                        - (if self.count_m > self.short_m {
                            self.short_m + 1
                        } else {
                            0
                        })) as usize];
                }
                if diffuse < 15 {
                    self.a_nl[self.count_n as usize] = out_jl - (out_il + out_kl + out_ll);
                    self.a_nr[self.count_n as usize] = out_jr - (out_ir + out_kr + out_lr);
                    self.count_n += 1;
                    if self.count_n < 0 || self.count_n > self.short_n {
                        self.count_n = 0;
                    }
                    out_nl = self.a_nl[(self.count_n
                        - (if self.count_n > self.short_n {
                            self.short_n + 1
                        } else {
                            0
                        })) as usize];
                    out_nr = self.a_nr[(self.count_n
                        - (if self.count_n > self.short_n {
                            self.short_n + 1
                        } else {
                            0
                        })) as usize];
                } else {
                    out_nl = out_jl
                        - (out_il + out_kl + out_ll)
                        - self.a_nl[(self.count_n + 1
                            - (if self.count_n + 1 > self.short_n {
                                self.short_n + 1
                            } else {
                                0
                            })) as usize]
                            * 0.6180339887498949;
                    self.a_nl[self.count_n as usize] = out_nl;
                    out_nl *= 0.6180339887498949;
                    out_nr = out_jr
                        - (out_ir + out_kr + out_lr)
                        - self.a_nr[(self.count_n + 1
                            - (if self.count_n + 1 > self.short_n {
                                self.short_n + 1
                            } else {
                                0
                            })) as usize]
                            * 0.6180339887498949;
                    self.a_nr[self.count_n as usize] = out_nr;
                    out_nr *= 0.6180339887498949;
                    self.count_n += 1;
                    if self.count_n < 0 || self.count_n > self.short_n {
                        self.count_n = 0;
                    }
                    out_nl += self.a_nl[(self.count_n
                        - (if self.count_n > self.short_n {
                            self.short_n + 1
                        } else {
                            0
                        })) as usize];
                    out_nr += self.a_nr[(self.count_n
                        - (if self.count_n > self.short_n {
                            self.short_n + 1
                        } else {
                            0
                        })) as usize];
                }
                if diffuse < 1 {
                    self.a_ol[self.count_o as usize] = out_kl - (out_il + out_jl + out_ll);
                    self.a_or[self.count_o as usize] = out_kr - (out_ir + out_jr + out_lr);
                    self.count_o += 1;
                    if self.count_o < 0 || self.count_o > self.short_o {
                        self.count_o = 0;
                    }
                    out_ol = self.a_ol[(self.count_o
                        - (if self.count_o > self.short_o {
                            self.short_o + 1
                        } else {
                            0
                        })) as usize];
                    out_or = self.a_or[(self.count_o
                        - (if self.count_o > self.short_o {
                            self.short_o + 1
                        } else {
                            0
                        })) as usize];
                } else {
                    out_ol = out_kl
                        - (out_il + out_jl + out_ll)
                        - self.a_ol[(self.count_o + 1
                            - (if self.count_o + 1 > self.short_o {
                                self.short_o + 1
                            } else {
                                0
                            })) as usize]
                            * 0.6180339887498949;
                    self.a_ol[self.count_o as usize] = out_ol;
                    out_ol *= 0.6180339887498949;
                    out_or = out_kr
                        - (out_ir + out_jr + out_lr)
                        - self.a_or[(self.count_o + 1
                            - (if self.count_o + 1 > self.short_o {
                                self.short_o + 1
                            } else {
                                0
                            })) as usize]
                            * 0.6180339887498949;
                    self.a_or[self.count_o as usize] = out_or;
                    out_or *= 0.6180339887498949;
                    self.count_o += 1;
                    if self.count_o < 0 || self.count_o > self.short_o {
                        self.count_o = 0;
                    }
                    out_ol += self.a_ol[(self.count_o
                        - (if self.count_o > self.short_o {
                            self.short_o + 1
                        } else {
                            0
                        })) as usize];
                    out_or += self.a_or[(self.count_o
                        - (if self.count_o > self.short_o {
                            self.short_o + 1
                        } else {
                            0
                        })) as usize];
                }
                if diffuse < 9 {
                    self.a_pl[self.count_p as usize] = out_ll - (out_il + out_jl + out_kl);
                    self.a_pr[self.count_p as usize] = out_lr - (out_ir + out_jr + out_kr);
                    self.count_p += 1;
                    if self.count_p < 0 || self.count_p > self.short_p {
                        self.count_p = 0;
                    }
                    out_pl = self.a_pl[(self.count_p
                        - (if self.count_p > self.short_p {
                            self.short_p + 1
                        } else {
                            0
                        })) as usize];
                    out_pr = self.a_pr[(self.count_p
                        - (if self.count_p > self.short_p {
                            self.short_p + 1
                        } else {
                            0
                        })) as usize];
                } else {
                    out_pl = out_ll
                        - (out_il + out_jl + out_kl)
                        - self.a_pl[(self.count_p + 1
                            - (if self.count_p + 1 > self.short_p {
                                self.short_p + 1
                            } else {
                                0
                            })) as usize]
                            * 0.6180339887498949;
                    self.a_pl[self.count_p as usize] = out_pl;
                    out_pl *= 0.6180339887498949;
                    out_pr = out_lr
                        - (out_ir + out_jr + out_kr)
                        - self.a_pr[(self.count_p + 1
                            - (if self.count_p + 1 > self.short_p {
                                self.short_p + 1
                            } else {
                                0
                            })) as usize]
                            * 0.6180339887498949;
                    self.a_pr[self.count_p as usize] = out_pr;
                    out_pr *= 0.6180339887498949;
                    self.count_p += 1;
                    if self.count_p < 0 || self.count_p > self.short_p {
                        self.count_p = 0;
                    }
                    out_pl += self.a_pl[(self.count_p
                        - (if self.count_p > self.short_p {
                            self.short_p + 1
                        } else {
                            0
                        })) as usize];
                    out_pr += self.a_pr[(self.count_p
                        - (if self.count_p > self.short_p {
                            self.short_p + 1
                        } else {
                            0
                        })) as usize];
                }
                let steer_al: f64 = out_ml - (out_nl + out_ol + out_pl);
                let steer_bl: f64 = out_nl - (out_ml + out_ol + out_pl);
                let steer_cl: f64 = out_ol - (out_ml + out_nl + out_pl);
                let steer_dl: f64 = out_pl - (out_ml + out_nl + out_ol);
                let steer_ar: f64 = out_mr - (out_nr + out_or + out_pr);
                let steer_br: f64 = out_nr - (out_mr + out_or + out_pr);
                let steer_cr: f64 = out_or - (out_mr + out_nr + out_pr);
                let steer_dr: f64 = out_pr - (out_mr + out_nr + out_or);
                self.feedback_al = steer_al * (1.0 - crossfade) + steer_ar * crossfade;
                self.feedback_bl = steer_bl * (1.0 - crossfade) + steer_br * crossfade;
                self.feedback_cl = steer_cl * (1.0 - crossfade) + steer_cr * crossfade;
                self.feedback_dl = steer_dl * (1.0 - crossfade) + steer_dr * crossfade;
                self.feedback_ar = steer_ar * (1.0 - crossfade) + steer_al * crossfade;
                self.feedback_br = steer_br * (1.0 - crossfade) + steer_bl * crossfade;
                self.feedback_cr = steer_cr * (1.0 - crossfade) + steer_cl * crossfade;
                self.feedback_dr = steer_dr * (1.0 - crossfade) + steer_dl * crossfade;
                input_sample_l = (out_ml + out_nl + out_ol + out_pl) / 16.0;
                input_sample_r = (out_mr + out_nr + out_or + out_pr) / 16.0;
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
            self.iir_out_l = input_sample_l * iir_ext + self.iir_out_l * (1.0 - iir_ext);
            input_sample_l = self.iir_out_l;
            self.iir_out_r = input_sample_r * iir_ext + self.iir_out_r * (1.0 - iir_ext);
            input_sample_r = self.iir_out_r;
            input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
            input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
