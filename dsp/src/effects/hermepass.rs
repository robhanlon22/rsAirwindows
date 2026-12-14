//! Hermepass · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Hermepass",
    "rsherm",
    &[Parameter::new("Cutoff", 0.5), Parameter::new("Slope", 0.5)],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    iir_al: f64,
    iir_bl: f64,
    iir_cl: f64,
    iir_dl: f64,
    iir_el: f64,
    iir_fl: f64,
    iir_gl: f64,
    iir_hl: f64,
    iir_ar: f64,
    iir_br: f64,
    iir_cr: f64,
    iir_dr: f64,
    iir_er: f64,
    iir_fr: f64,
    iir_gr: f64,
    iir_hr: f64,
    fp_flip: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            noise: crate::noise::Stereo::default(),
            iir_al: 0.0,
            iir_bl: 0.0,
            iir_cl: 0.0,
            iir_dl: 0.0,
            iir_el: 0.0,
            iir_fl: 0.0,
            iir_gl: 0.0,
            iir_hl: 0.0,
            iir_ar: 0.0,
            iir_br: 0.0,
            iir_cr: 0.0,
            iir_dr: 0.0,
            iir_er: 0.0,
            iir_fr: 0.0,
            iir_gr: 0.0,
            iir_hr: 0.0,
            fp_flip: true,
        }
    }
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_cutoff, control_slope] = params;
        let overallscale = crate::math::scale(sample_rate);
        let fp_old: f64 = 0.6180339887498949;
        let fp_new: f64 = 1.0 - fp_old;
        let rangescale: f64 = 0.1 / overallscale;
        let mut cutoff = f64::powf(f64::from(control_cutoff), 3.0);
        let mut slope = f64::powf(f64::from(control_slope), 3.0) * 6.0;
        let new_a: f64 = cutoff * rangescale;
        let new_b: f64 = new_a;
        let new_c: f64 = cutoff * rangescale;
        cutoff = cutoff * fp_old + 1e-05 * fp_new;
        let new_d: f64 = cutoff * rangescale;
        cutoff = cutoff * fp_old + 1e-05 * fp_new;
        let new_e: f64 = cutoff * rangescale;
        cutoff = cutoff * fp_old + 1e-05 * fp_new;
        let new_f: f64 = cutoff * rangescale;
        cutoff = cutoff * fp_old + 1e-05 * fp_new;
        let new_g: f64 = cutoff * rangescale;
        cutoff = cutoff * fp_old + 1e-05 * fp_new;
        let new_h: f64 = cutoff * rangescale;
        let old_a: f64 = 1.0 - new_a;
        let old_b: f64 = 1.0 - new_b;
        let old_c: f64 = 1.0 - new_c;
        let old_d: f64 = 1.0 - new_d;
        let old_e: f64 = 1.0 - new_e;
        let old_f: f64 = 1.0 - new_f;
        let old_g: f64 = 1.0 - new_g;
        let old_h: f64 = 1.0 - new_h;
        let mut poles_c: f64;
        let mut poles_d: f64;
        let mut poles_e: f64;
        let mut poles_f: f64;
        let mut poles_g: f64;
        let mut poles_h: f64;
        poles_c = slope;
        if slope > 1.0 {
            poles_c = 1.0;
        }
        slope -= 1.0;
        if slope < 0.0 {
            slope = 0.0;
        }
        poles_d = slope;
        if slope > 1.0 {
            poles_d = 1.0;
        }
        slope -= 1.0;
        if slope < 0.0 {
            slope = 0.0;
        }
        poles_e = slope;
        if slope > 1.0 {
            poles_e = 1.0;
        }
        slope -= 1.0;
        if slope < 0.0 {
            slope = 0.0;
        }
        poles_f = slope;
        if slope > 1.0 {
            poles_f = 1.0;
        }
        slope -= 1.0;
        if slope < 0.0 {
            slope = 0.0;
        }
        poles_g = slope;
        if slope > 1.0 {
            poles_g = 1.0;
        }
        slope -= 1.0;
        if slope < 0.0 {
            slope = 0.0;
        }
        poles_h = slope;
        if slope > 1.0 {
            poles_h = 1.0;
        }

        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut temp_sample_l: f64;
        let mut temp_sample_r: f64;
        let mut correction: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            temp_sample_l = input_sample_l;
            temp_sample_r = input_sample_r;
            if self.fp_flip {
                self.iir_al = self.iir_al * old_a + temp_sample_l * new_a;
                temp_sample_l -= self.iir_al;
                correction = self.iir_al;
            } else {
                self.iir_bl = self.iir_bl * old_b + temp_sample_l * new_b;
                temp_sample_l -= self.iir_bl;
                correction = self.iir_bl;
            }
            self.iir_cl = self.iir_cl * old_c + temp_sample_l * new_c;
            temp_sample_l -= self.iir_cl;
            self.iir_dl = self.iir_dl * old_d + temp_sample_l * new_d;
            temp_sample_l -= self.iir_dl;
            self.iir_el = self.iir_el * old_e + temp_sample_l * new_e;
            temp_sample_l -= self.iir_el;
            self.iir_fl = self.iir_fl * old_f + temp_sample_l * new_f;
            temp_sample_l -= self.iir_fl;
            self.iir_gl = self.iir_gl * old_g + temp_sample_l * new_g;
            temp_sample_l -= self.iir_gl;
            self.iir_hl = self.iir_hl * old_h + temp_sample_l * new_h;

            if poles_c == 1.0 {
                correction += self.iir_cl;
            }
            if poles_c > 0.0 && poles_c < 1.0 {
                correction += self.iir_cl * poles_c;
            }
            if poles_d == 1.0 {
                correction += self.iir_dl;
            }
            if poles_d > 0.0 && poles_d < 1.0 {
                correction += self.iir_dl * poles_d;
            }
            if poles_e == 1.0 {
                correction += self.iir_el;
            }
            if poles_e > 0.0 && poles_e < 1.0 {
                correction += self.iir_el * poles_e;
            }
            if poles_f == 1.0 {
                correction += self.iir_fl;
            }
            if poles_f > 0.0 && poles_f < 1.0 {
                correction += self.iir_fl * poles_f;
            }
            if poles_g == 1.0 {
                correction += self.iir_gl;
            }
            if poles_g > 0.0 && poles_g < 1.0 {
                correction += self.iir_gl * poles_g;
            }
            if poles_h == 1.0 {
                correction += self.iir_hl;
            }
            if poles_h > 0.0 && poles_h < 1.0 {
                correction += self.iir_hl * poles_h;
            }
            input_sample_l -= correction;
            if self.fp_flip {
                self.iir_ar = self.iir_ar * old_a + temp_sample_r * new_a;
                temp_sample_r -= self.iir_ar;
                correction = self.iir_ar;
            } else {
                self.iir_br = self.iir_br * old_b + temp_sample_r * new_b;
                temp_sample_r -= self.iir_br;
                correction = self.iir_br;
            }
            self.iir_cr = self.iir_cr * old_c + temp_sample_r * new_c;
            temp_sample_r -= self.iir_cr;
            self.iir_dr = self.iir_dr * old_d + temp_sample_r * new_d;
            temp_sample_r -= self.iir_dr;
            self.iir_er = self.iir_er * old_e + temp_sample_r * new_e;
            temp_sample_r -= self.iir_er;
            self.iir_fr = self.iir_fr * old_f + temp_sample_r * new_f;
            temp_sample_r -= self.iir_fr;
            self.iir_gr = self.iir_gr * old_g + temp_sample_r * new_g;
            temp_sample_r -= self.iir_gr;
            self.iir_hr = self.iir_hr * old_h + temp_sample_r * new_h;

            if poles_c == 1.0 {
                correction += self.iir_cr;
            }
            if poles_c > 0.0 && poles_c < 1.0 {
                correction += self.iir_cr * poles_c;
            }
            if poles_d == 1.0 {
                correction += self.iir_dr;
            }
            if poles_d > 0.0 && poles_d < 1.0 {
                correction += self.iir_dr * poles_d;
            }
            if poles_e == 1.0 {
                correction += self.iir_er;
            }
            if poles_e > 0.0 && poles_e < 1.0 {
                correction += self.iir_er * poles_e;
            }
            if poles_f == 1.0 {
                correction += self.iir_fr;
            }
            if poles_f > 0.0 && poles_f < 1.0 {
                correction += self.iir_fr * poles_f;
            }
            if poles_g == 1.0 {
                correction += self.iir_gr;
            }
            if poles_g > 0.0 && poles_g < 1.0 {
                correction += self.iir_gr * poles_g;
            }
            if poles_h == 1.0 {
                correction += self.iir_hr;
            }
            if poles_h > 0.0 && poles_h < 1.0 {
                correction += self.iir_hr * poles_h;
            }
            input_sample_r -= correction;
            self.fp_flip = !self.fp_flip;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
