//! Point · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Point",
    "rspoit",
    &[
        Parameter::new("Input Trim", 0.5)
            .linear(-12.0, 12.0)
            .unit("dB"),
        Parameter::new("Point", 0.5).linear(-1.0, 1.0),
        Parameter::new("Reaction Speed", 0.5),
    ],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    fp_flip: bool,
    nib_al: f64,
    nob_al: f64,
    nib_bl: f64,
    nob_bl: f64,
    nib_ar: f64,
    nob_ar: f64,
    nib_br: f64,
    nob_br: f64,
}

impl Default for State {
    fn default() -> Self {
        Self {
            noise: crate::noise::Stereo::default(),
            fp_flip: true,
            nib_al: 0.0,
            nob_al: 0.0,
            nib_bl: 0.0,
            nob_bl: 0.0,
            nib_ar: 0.0,
            nob_ar: 0.0,
            nib_br: 0.0,
            nob_br: 0.0,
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
        let &[control_input_trim, control_point, control_reaction_speed] = params;
        let overallscale = crate::math::scale(sample_rate);
        let gaintrim = f64::powf(10.0, (f64::from(control_input_trim) * 24.0 - 12.0) / 20.0);
        let mut nib_div: f64 = 1.0 / f64::powf(f64::from(control_reaction_speed) + 0.2, 7.0);
        nib_div /= overallscale;

        let nob_div: f64 = if f64::from(control_point) * 2.0 - 1.0 > 0.0 {
            nib_div / (1.001 - (f64::from(control_point) * 2.0 - 1.0))
        } else {
            nib_div * (1.001 - f64::powf((f64::from(control_point) * 2.0 - 1.0) * 0.75, 2.0))
        };
        let mut nibnob_factor: f64 = 0.0;
        let mut absolute: f64;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            input_sample_l *= gaintrim;
            absolute = f64::abs(input_sample_l);
            if self.fp_flip {
                self.nib_al += absolute / nib_div;
                self.nib_al /= 1.0 + 1.0 / nib_div;
                self.nob_al += absolute / nob_div;
                self.nob_al /= 1.0 + 1.0 / nob_div;
                if self.nob_al > 0.0 {
                    nibnob_factor = self.nib_al / self.nob_al;
                }
            } else {
                self.nib_bl += absolute / nib_div;
                self.nib_bl /= 1.0 + 1.0 / nib_div;
                self.nob_bl += absolute / nob_div;
                self.nob_bl /= 1.0 + 1.0 / nob_div;
                if self.nob_bl > 0.0 {
                    nibnob_factor = self.nib_bl / self.nob_bl;
                }
            }
            input_sample_l *= nibnob_factor;
            input_sample_r *= gaintrim;
            absolute = f64::abs(input_sample_r);
            if self.fp_flip {
                self.nib_ar += absolute / nib_div;
                self.nib_ar /= 1.0 + 1.0 / nib_div;
                self.nob_ar += absolute / nob_div;
                self.nob_ar /= 1.0 + 1.0 / nob_div;
                if self.nob_ar > 0.0 {
                    nibnob_factor = self.nib_ar / self.nob_ar;
                }
            } else {
                self.nib_br += absolute / nib_div;
                self.nib_br /= 1.0 + 1.0 / nib_div;
                self.nob_br += absolute / nob_div;
                self.nob_br /= 1.0 + 1.0 / nob_div;
                if self.nob_br > 0.0 {
                    nibnob_factor = self.nib_br / self.nob_br;
                }
            }
            input_sample_r *= nibnob_factor;
            self.fp_flip = !self.fp_flip;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
