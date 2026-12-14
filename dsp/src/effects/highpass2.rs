//! Highpass2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Highpass2",
    "rshpat",
    &[
        Parameter::new("Hipass", 0.0),
        Parameter::new("Ls/Tite", 0.5).linear(-1.0, 1.0),
        Parameter::new("Poles", 0.25).linear(0.0, 4.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    iir_sample_al: f64,
    iir_sample_bl: f64,
    iir_sample_cl: f64,
    iir_sample_dl: f64,
    iir_sample_el: f64,
    iir_sample_fl: f64,
    iir_sample_gl: f64,
    iir_sample_hl: f64,
    iir_sample_ar: f64,
    iir_sample_br: f64,
    iir_sample_cr: f64,
    iir_sample_dr: f64,
    iir_sample_er: f64,
    iir_sample_fr: f64,
    iir_sample_gr: f64,
    iir_sample_hr: f64,
    fp_flip: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            noise: crate::noise::Stereo::default(),
            iir_sample_al: 0.0,
            iir_sample_bl: 0.0,
            iir_sample_cl: 0.0,
            iir_sample_dl: 0.0,
            iir_sample_el: 0.0,
            iir_sample_fl: 0.0,
            iir_sample_gl: 0.0,
            iir_sample_hl: 0.0,
            iir_sample_ar: 0.0,
            iir_sample_br: 0.0,
            iir_sample_cr: 0.0,
            iir_sample_dr: 0.0,
            iir_sample_er: 0.0,
            iir_sample_fr: 0.0,
            iir_sample_gr: 0.0,
            iir_sample_hr: 0.0,
            fp_flip: true,
        }
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_hipass, control_ls_tite, control_poles, control_dry_wet] = params;
        let mut iir_amount = f64::from(control_hipass);
        let mut tight = f64::from(control_ls_tite) * 2.0 - 1.0;
        iir_amount = iir_amount.clamp(1e-07, 1.0);
        if tight < 0.0 {
            tight *= 0.5;
        }
        let mut offset_l: f64;
        let mut offset_r: f64;
        let [a_wet, b_wet, c_wet, d_wet] = crate::math::stage_mix(f64::from(control_poles));
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            if tight > 0.0 {
                offset_l = 1.0 - tight + f64::abs(input_sample_l) * tight;
            } else {
                offset_l = 1.0 + tight + (1.0 - f64::abs(input_sample_l)) * tight;
            }
            offset_l = offset_l.clamp(1e-07, 1.0);
            if tight > 0.0 {
                offset_r = 1.0 - tight + f64::abs(input_sample_r) * tight;
            } else {
                offset_r = 1.0 + tight + (1.0 - f64::abs(input_sample_r)) * tight;
            }
            offset_r = offset_r.clamp(1e-07, 1.0);
            if self.fp_flip {
                if a_wet > 0.0 {
                    self.iir_sample_al = self.iir_sample_al * (1.0 - offset_l * iir_amount)
                        + input_sample_l * (offset_l * iir_amount);
                    input_sample_l = (input_sample_l - self.iir_sample_al) * a_wet
                        + input_sample_l * (1.0 - a_wet);
                    self.iir_sample_ar = self.iir_sample_ar * (1.0 - offset_r * iir_amount)
                        + input_sample_r * (offset_r * iir_amount);
                    input_sample_r = (input_sample_r - self.iir_sample_ar) * a_wet
                        + input_sample_r * (1.0 - a_wet);
                }
                if b_wet > 0.0 {
                    self.iir_sample_cl = self.iir_sample_cl * (1.0 - offset_l * iir_amount)
                        + input_sample_l * (offset_l * iir_amount);
                    input_sample_l = (input_sample_l - self.iir_sample_cl) * b_wet
                        + input_sample_l * (1.0 - b_wet);
                    self.iir_sample_cr = self.iir_sample_cr * (1.0 - offset_r * iir_amount)
                        + input_sample_r * (offset_r * iir_amount);
                    input_sample_r = (input_sample_r - self.iir_sample_cr) * b_wet
                        + input_sample_r * (1.0 - b_wet);
                }
                if c_wet > 0.0 {
                    self.iir_sample_el = self.iir_sample_el * (1.0 - offset_l * iir_amount)
                        + input_sample_l * (offset_l * iir_amount);
                    input_sample_l = (input_sample_l - self.iir_sample_el) * c_wet
                        + input_sample_l * (1.0 - c_wet);
                    self.iir_sample_er = self.iir_sample_er * (1.0 - offset_r * iir_amount)
                        + input_sample_r * (offset_r * iir_amount);
                    input_sample_r = (input_sample_r - self.iir_sample_er) * c_wet
                        + input_sample_r * (1.0 - c_wet);
                }
                if d_wet > 0.0 {
                    self.iir_sample_gl = self.iir_sample_gl * (1.0 - offset_l * iir_amount)
                        + input_sample_l * (offset_l * iir_amount);
                    input_sample_l = (input_sample_l - self.iir_sample_gl) * d_wet
                        + input_sample_l * (1.0 - d_wet);
                    self.iir_sample_gr = self.iir_sample_gr * (1.0 - offset_r * iir_amount)
                        + input_sample_r * (offset_r * iir_amount);
                    input_sample_r = (input_sample_r - self.iir_sample_gr) * d_wet
                        + input_sample_r * (1.0 - d_wet);
                }
            } else {
                if a_wet > 0.0 {
                    self.iir_sample_bl = self.iir_sample_bl * (1.0 - offset_l * iir_amount)
                        + input_sample_l * (offset_l * iir_amount);
                    input_sample_l = (input_sample_l - self.iir_sample_bl) * a_wet
                        + input_sample_l * (1.0 - a_wet);
                    self.iir_sample_br = self.iir_sample_br * (1.0 - offset_r * iir_amount)
                        + input_sample_r * (offset_r * iir_amount);
                    input_sample_r = (input_sample_r - self.iir_sample_br) * a_wet
                        + input_sample_r * (1.0 - a_wet);
                }
                if b_wet > 0.0 {
                    self.iir_sample_dl = self.iir_sample_dl * (1.0 - offset_l * iir_amount)
                        + input_sample_l * (offset_l * iir_amount);
                    input_sample_l = (input_sample_l - self.iir_sample_dl) * b_wet
                        + input_sample_l * (1.0 - b_wet);
                    self.iir_sample_dr = self.iir_sample_dr * (1.0 - offset_r * iir_amount)
                        + input_sample_r * (offset_r * iir_amount);
                    input_sample_r = (input_sample_r - self.iir_sample_dr) * b_wet
                        + input_sample_r * (1.0 - b_wet);
                }
                if c_wet > 0.0 {
                    self.iir_sample_fl = self.iir_sample_fl * (1.0 - offset_l * iir_amount)
                        + input_sample_l * (offset_l * iir_amount);
                    input_sample_l = (input_sample_l - self.iir_sample_fl) * c_wet
                        + input_sample_l * (1.0 - c_wet);
                    self.iir_sample_fr = self.iir_sample_fr * (1.0 - offset_r * iir_amount)
                        + input_sample_r * (offset_r * iir_amount);
                    input_sample_r = (input_sample_r - self.iir_sample_fr) * c_wet
                        + input_sample_r * (1.0 - c_wet);
                }
                if d_wet > 0.0 {
                    self.iir_sample_hl = self.iir_sample_hl * (1.0 - offset_l * iir_amount)
                        + input_sample_l * (offset_l * iir_amount);
                    input_sample_l = (input_sample_l - self.iir_sample_hl) * d_wet
                        + input_sample_l * (1.0 - d_wet);
                    self.iir_sample_hr = self.iir_sample_hr * (1.0 - offset_r * iir_amount)
                        + input_sample_r * (offset_r * iir_amount);
                    input_sample_r = (input_sample_r - self.iir_sample_hr) * d_wet
                        + input_sample_r * (1.0 - d_wet);
                }
            }
            if wet != 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            self.fp_flip = !self.fp_flip;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
