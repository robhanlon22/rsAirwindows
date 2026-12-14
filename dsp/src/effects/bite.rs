//! Bite · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Bite",
    "rsbite",
    &[
        Parameter::new("Bite", 0.5).linear(-1.0, 1.0),
        Parameter::new("Output Level", 1.0),
    ],
)
.with_latency(4);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
    sample_al: f64,
    sample_bl: f64,
    sample_cl: f64,
    sample_dl: f64,
    sample_el: f64,
    sample_fl: f64,
    sample_gl: f64,
    sample_hl: f64,
    sample_il: f64,
    sample_ar: f64,
    sample_br: f64,
    sample_cr: f64,
    sample_dr: f64,
    sample_er: f64,
    sample_fr: f64,
    sample_gr: f64,
    sample_hr: f64,
    sample_ir: f64,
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
        let &[control_bite, control_output_level] = params;
        let mut overallscale: f64 = 1.3;
        overallscale /= 44100.0;
        overallscale *= sample_rate;
        let gain = (f64::from(control_bite) * 2.0 - 1.0) * overallscale;
        let outputgain = f64::from(control_output_level);
        let mut mid_a: f64;
        let mut mid_b: f64;
        let mut mid_c: f64;
        let mut mid_d: f64;
        let mut trigger: f64;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            self.sample_il = self.sample_hl;
            self.sample_hl = self.sample_gl;
            self.sample_gl = self.sample_fl;
            self.sample_fl = self.sample_el;
            self.sample_el = self.sample_dl;
            self.sample_dl = self.sample_cl;
            self.sample_cl = self.sample_bl;
            self.sample_bl = self.sample_al;
            self.sample_al = *left_sample;
            self.sample_ir = self.sample_hr;
            self.sample_hr = self.sample_gr;
            self.sample_gr = self.sample_fr;
            self.sample_fr = self.sample_er;
            self.sample_er = self.sample_dr;
            self.sample_dr = self.sample_cr;
            self.sample_cr = self.sample_br;
            self.sample_br = self.sample_ar;
            self.sample_ar = *right_sample;
            if f64::abs(self.sample_al) < 1.18e-23 {
                self.sample_al = f64::from(self.noise.left) * 1.18e-17;
            }
            if f64::abs(self.sample_ar) < 1.18e-23 {
                self.sample_ar = f64::from(self.noise.right) * 1.18e-17;
            }
            mid_a = self.sample_al - self.sample_el;
            mid_b = self.sample_il - self.sample_el;
            mid_c = self.sample_cl - self.sample_el;
            mid_d = self.sample_gl - self.sample_el;
            mid_a *= ((self.sample_bl + self.sample_cl + self.sample_dl) / 3.0
                - (self.sample_al + self.sample_el) / 2.0)
                * gain;
            mid_b *= ((self.sample_fl + self.sample_gl + self.sample_hl) / 3.0
                - (self.sample_el + self.sample_il) / 2.0)
                * gain;
            mid_c *= (self.sample_dl - (self.sample_cl + self.sample_el) / 2.0) * gain;
            mid_d *= (self.sample_fl - (self.sample_el + self.sample_gl) / 2.0) * gain;
            trigger = f64::sin(mid_a + mid_b + mid_c + mid_d);
            input_sample_l = self.sample_el + trigger * 8.0;
            mid_a = self.sample_ar - self.sample_er;
            mid_b = self.sample_ir - self.sample_er;
            mid_c = self.sample_cr - self.sample_er;
            mid_d = self.sample_gr - self.sample_er;
            mid_a *= ((self.sample_br + self.sample_cr + self.sample_dr) / 3.0
                - (self.sample_ar + self.sample_er) / 2.0)
                * gain;
            mid_b *= ((self.sample_fr + self.sample_gr + self.sample_hr) / 3.0
                - (self.sample_er + self.sample_ir) / 2.0)
                * gain;
            mid_c *= (self.sample_dr - (self.sample_cr + self.sample_er) / 2.0) * gain;
            mid_d *= (self.sample_fr - (self.sample_er + self.sample_gr) / 2.0) * gain;
            trigger = f64::sin(mid_a + mid_b + mid_c + mid_d);
            input_sample_r = self.sample_er + trigger * 8.0;
            if outputgain != 1.0 {
                input_sample_l *= outputgain;
                input_sample_r *= outputgain;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
