//! Smooth · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Smooth",
    "rssmoo",
    &[
        Parameter::new("Smooth", 0.0),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    last_sample_al: f64,
    gain_al: f64,
    last_sample_bl: f64,
    gain_bl: f64,
    last_sample_cl: f64,
    gain_cl: f64,
    last_sample_dl: f64,
    gain_dl: f64,
    last_sample_el: f64,
    gain_el: f64,
    last_sample_ar: f64,
    gain_ar: f64,
    last_sample_br: f64,
    gain_br: f64,
    last_sample_cr: f64,
    gain_cr: f64,
    last_sample_dr: f64,
    gain_dr: f64,
    last_sample_er: f64,
    gain_er: f64,
}

impl Default for State {
    fn default() -> Self {
        Self {
            noise: crate::noise::Stereo::default(),
            last_sample_al: 0.0,
            gain_al: 1.0,
            last_sample_bl: 0.0,
            gain_bl: 1.0,
            last_sample_cl: 0.0,
            gain_cl: 1.0,
            last_sample_dl: 0.0,
            gain_dl: 1.0,
            last_sample_el: 0.0,
            gain_el: 1.0,
            last_sample_ar: 0.0,
            gain_ar: 1.0,
            last_sample_br: 0.0,
            gain_br: 1.0,
            last_sample_cr: 0.0,
            gain_cr: 1.0,
            last_sample_dr: 0.0,
            gain_dr: 1.0,
            last_sample_er: 0.0,
            gain_er: 1.0,
        }
    }
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_smooth, control_output, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut clamp: f64;
        let mut chase = f64::powf(f64::from(control_smooth), 2.0);
        let makeup: f64 = (1.0 + chase * 1.6) * f64::from(control_output);
        let ratio: f64 = chase * 24.0;
        chase /= overallscale;
        chase *= 0.083;
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            clamp = f64::abs(input_sample_l - self.last_sample_al);
            clamp = f64::sin(clamp * ratio);
            self.last_sample_al = input_sample_l;
            self.gain_al *= 1.0 - chase;
            self.gain_al += (1.0 - clamp) * chase;
            self.gain_al = self.gain_al.clamp(0.0, 1.0);
            if self.gain_al != 1.0 {
                input_sample_l *= self.gain_al;
            }
            clamp = f64::abs(input_sample_l - self.last_sample_bl);
            clamp = f64::sin(clamp * ratio);
            self.last_sample_bl = input_sample_l;
            self.gain_bl *= 1.0 - chase;
            self.gain_bl += (1.0 - clamp) * chase;
            self.gain_bl = self.gain_bl.clamp(0.0, 1.0);
            if self.gain_bl != 1.0 {
                input_sample_l *= self.gain_bl;
            }
            clamp = f64::abs(input_sample_l - self.last_sample_cl);
            clamp = f64::sin(clamp * ratio);
            self.last_sample_cl = input_sample_l;
            self.gain_cl *= 1.0 - chase;
            self.gain_cl += (1.0 - clamp) * chase;
            self.gain_cl = self.gain_cl.clamp(0.0, 1.0);
            if self.gain_cl != 1.0 {
                input_sample_l *= self.gain_cl;
            }
            clamp = f64::abs(input_sample_l - self.last_sample_dl);
            clamp = f64::sin(clamp * ratio);
            self.last_sample_dl = input_sample_l;
            self.gain_dl *= 1.0 - chase;
            self.gain_dl += (1.0 - clamp) * chase;
            self.gain_dl = self.gain_dl.clamp(0.0, 1.0);
            if self.gain_dl != 1.0 {
                input_sample_l *= self.gain_dl;
            }
            clamp = f64::abs(input_sample_l - self.last_sample_el);
            clamp = f64::sin(clamp * ratio);
            self.last_sample_el = input_sample_l;
            self.gain_el *= 1.0 - chase;
            self.gain_el += (1.0 - clamp) * chase;
            self.gain_el = self.gain_el.clamp(0.0, 1.0);
            if self.gain_el != 1.0 {
                input_sample_l *= self.gain_el;
            }
            clamp = f64::abs(input_sample_r - self.last_sample_ar);
            clamp = f64::sin(clamp * ratio);
            self.last_sample_ar = input_sample_r;
            self.gain_ar *= 1.0 - chase;
            self.gain_ar += (1.0 - clamp) * chase;
            self.gain_ar = self.gain_ar.clamp(0.0, 1.0);
            if self.gain_ar != 1.0 {
                input_sample_r *= self.gain_ar;
            }
            clamp = f64::abs(input_sample_r - self.last_sample_br);
            clamp = f64::sin(clamp * ratio);
            self.last_sample_br = input_sample_r;
            self.gain_br *= 1.0 - chase;
            self.gain_br += (1.0 - clamp) * chase;
            self.gain_br = self.gain_br.clamp(0.0, 1.0);
            if self.gain_br != 1.0 {
                input_sample_r *= self.gain_br;
            }
            clamp = f64::abs(input_sample_r - self.last_sample_cr);
            clamp = f64::sin(clamp * ratio);
            self.last_sample_cr = input_sample_r;
            self.gain_cr *= 1.0 - chase;
            self.gain_cr += (1.0 - clamp) * chase;
            self.gain_cr = self.gain_cr.clamp(0.0, 1.0);
            if self.gain_cr != 1.0 {
                input_sample_r *= self.gain_cr;
            }
            clamp = f64::abs(input_sample_r - self.last_sample_dr);
            clamp = f64::sin(clamp * ratio);
            self.last_sample_dr = input_sample_r;
            self.gain_dr *= 1.0 - chase;
            self.gain_dr += (1.0 - clamp) * chase;
            self.gain_dr = self.gain_dr.clamp(0.0, 1.0);
            if self.gain_dr != 1.0 {
                input_sample_r *= self.gain_dr;
            }
            clamp = f64::abs(input_sample_r - self.last_sample_er);
            clamp = f64::sin(clamp * ratio);
            self.last_sample_er = input_sample_r;
            self.gain_er *= 1.0 - chase;
            self.gain_er += (1.0 - clamp) * chase;
            self.gain_er = self.gain_er.clamp(0.0, 1.0);
            if self.gain_er != 1.0 {
                input_sample_r *= self.gain_er;
            }
            if makeup != 1.0 {
                input_sample_l *= makeup;
                input_sample_r *= makeup;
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
