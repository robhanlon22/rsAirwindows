//! Interstage · Airwindows (MIT)
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Interstage", "rsinte", &[]);

#[derive(Debug)]
struct State {
    iir_sample_al: f64,
    iir_sample_bl: f64,
    iir_sample_cl: f64,
    iir_sample_dl: f64,
    iir_sample_el: f64,
    iir_sample_fl: f64,
    last_sample_l: f64,
    iir_sample_ar: f64,
    iir_sample_br: f64,
    iir_sample_cr: f64,
    iir_sample_dr: f64,
    iir_sample_er: f64,
    iir_sample_fr: f64,
    last_sample_r: f64,
    noise: crate::noise::Stereo,
    flip: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            iir_sample_al: 0.0,
            iir_sample_bl: 0.0,
            iir_sample_cl: 0.0,
            iir_sample_dl: 0.0,
            iir_sample_el: 0.0,
            iir_sample_fl: 0.0,
            last_sample_l: 0.0,
            iir_sample_ar: 0.0,
            iir_sample_br: 0.0,
            iir_sample_cr: 0.0,
            iir_sample_dr: 0.0,
            iir_sample_er: 0.0,
            iir_sample_fr: 0.0,
            last_sample_r: 0.0,
            noise: crate::noise::Stereo::default(),
            flip: true,
        }
    }
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let overallscale = crate::math::scale(sample_rate);
        let first_stage: f64 = 0.381966011250105 / overallscale;
        let iir_amount: f64 = 0.00295 / overallscale;
        let threshold: f64 = 0.381966011250105;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            input_sample_l = (input_sample_l + self.last_sample_l) * 0.5;
            input_sample_r = (input_sample_r + self.last_sample_r) * 0.5;
            if self.flip {
                self.iir_sample_al =
                    self.iir_sample_al * (1.0 - first_stage) + input_sample_l * first_stage;
                input_sample_l = self.iir_sample_al;
                self.iir_sample_cl =
                    self.iir_sample_cl * (1.0 - iir_amount) + input_sample_l * iir_amount;
                input_sample_l = self.iir_sample_cl;
                self.iir_sample_el =
                    self.iir_sample_el * (1.0 - iir_amount) + input_sample_l * iir_amount;
                input_sample_l = self.iir_sample_el;
                input_sample_l = dry_sample_l - input_sample_l;
                if input_sample_l - self.iir_sample_al > threshold {
                    input_sample_l = self.iir_sample_al + threshold;
                }
                if input_sample_l - self.iir_sample_al < -threshold {
                    input_sample_l = self.iir_sample_al - threshold;
                }
                self.iir_sample_ar =
                    self.iir_sample_ar * (1.0 - first_stage) + input_sample_r * first_stage;
                input_sample_r = self.iir_sample_ar;
                self.iir_sample_cr =
                    self.iir_sample_cr * (1.0 - iir_amount) + input_sample_r * iir_amount;
                input_sample_r = self.iir_sample_cr;
                self.iir_sample_er =
                    self.iir_sample_er * (1.0 - iir_amount) + input_sample_r * iir_amount;
                input_sample_r = self.iir_sample_er;
                input_sample_r = dry_sample_r - input_sample_r;
                if input_sample_r - self.iir_sample_ar > threshold {
                    input_sample_r = self.iir_sample_ar + threshold;
                }
                if input_sample_r - self.iir_sample_ar < -threshold {
                    input_sample_r = self.iir_sample_ar - threshold;
                }
            } else {
                self.iir_sample_bl =
                    self.iir_sample_bl * (1.0 - first_stage) + input_sample_l * first_stage;
                input_sample_l = self.iir_sample_bl;
                self.iir_sample_dl =
                    self.iir_sample_dl * (1.0 - iir_amount) + input_sample_l * iir_amount;
                input_sample_l = self.iir_sample_dl;
                self.iir_sample_fl =
                    self.iir_sample_fl * (1.0 - iir_amount) + input_sample_l * iir_amount;
                input_sample_l = self.iir_sample_fl;
                input_sample_l = dry_sample_l - input_sample_l;
                if input_sample_l - self.iir_sample_bl > threshold {
                    input_sample_l = self.iir_sample_bl + threshold;
                }
                if input_sample_l - self.iir_sample_bl < -threshold {
                    input_sample_l = self.iir_sample_bl - threshold;
                }
                self.iir_sample_br =
                    self.iir_sample_br * (1.0 - first_stage) + input_sample_r * first_stage;
                input_sample_r = self.iir_sample_br;
                self.iir_sample_dr =
                    self.iir_sample_dr * (1.0 - iir_amount) + input_sample_r * iir_amount;
                input_sample_r = self.iir_sample_dr;
                self.iir_sample_fr =
                    self.iir_sample_fr * (1.0 - iir_amount) + input_sample_r * iir_amount;
                input_sample_r = self.iir_sample_fr;
                input_sample_r = dry_sample_r - input_sample_r;
                if input_sample_r - self.iir_sample_br > threshold {
                    input_sample_r = self.iir_sample_br + threshold;
                }
                if input_sample_r - self.iir_sample_br < -threshold {
                    input_sample_r = self.iir_sample_br - threshold;
                }
            }
            self.flip = !self.flip;
            self.last_sample_l = input_sample_l;
            self.last_sample_r = input_sample_r;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
