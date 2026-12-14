//! Highpass · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Highpass",
    "rshpas",
    &[
        Parameter::new("Highpass", 0.0),
        Parameter::new("Loose/Tight", 0.5).linear(-1.0, 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    iir_sample_al: f64,
    iir_sample_bl: f64,
    iir_sample_ar: f64,
    iir_sample_br: f64,
    fp_flip: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            noise: crate::noise::Stereo::default(),
            iir_sample_al: 0.0,
            iir_sample_bl: 0.0,
            iir_sample_ar: 0.0,
            iir_sample_br: 0.0,
            fp_flip: true,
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
        let &[control_highpass, control_loose_tight, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut iir_amount = f64::powf(f64::from(control_highpass), 3.0) / overallscale;
        let mut tight = f64::from(control_loose_tight) * 2.0 - 1.0;
        let wet = f64::from(control_dry_wet);
        let mut offset: f64;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut output_sample_l: f64;
        let mut output_sample_r: f64;
        iir_amount += iir_amount * tight * tight;
        if tight > 0.0 {
            tight /= 1.5;
        } else {
            tight /= 3.0;
        }
        iir_amount = iir_amount.clamp(0.0, 1.0);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            output_sample_l = input_sample_l;
            output_sample_r = input_sample_r;
            if tight > 0.0 {
                offset = 1.0 - tight + f64::abs(input_sample_l) * tight;
            } else {
                offset = 1.0 + tight + (1.0 - f64::abs(input_sample_l)) * tight;
            }
            offset = offset.clamp(0.0, 1.0);
            if self.fp_flip {
                self.iir_sample_al = self.iir_sample_al * (1.0 - offset * iir_amount)
                    + input_sample_l * (offset * iir_amount);
                output_sample_l -= self.iir_sample_al;
            } else {
                self.iir_sample_bl = self.iir_sample_bl * (1.0 - offset * iir_amount)
                    + input_sample_l * (offset * iir_amount);
                output_sample_l -= self.iir_sample_bl;
            }
            if tight > 0.0 {
                offset = 1.0 - tight + f64::abs(input_sample_r) * tight;
            } else {
                offset = 1.0 + tight + (1.0 - f64::abs(input_sample_r)) * tight;
            }
            offset = offset.clamp(0.0, 1.0);
            if self.fp_flip {
                self.iir_sample_ar = self.iir_sample_ar * (1.0 - offset * iir_amount)
                    + input_sample_r * (offset * iir_amount);
                output_sample_r -= self.iir_sample_ar;
            } else {
                self.iir_sample_br = self.iir_sample_br * (1.0 - offset * iir_amount)
                    + input_sample_r * (offset * iir_amount);
                output_sample_r -= self.iir_sample_br;
            }
            self.fp_flip = !self.fp_flip;
            if wet < 1.0 {
                output_sample_l = output_sample_l * wet + input_sample_l * (1.0 - wet);
            }
            if wet < 1.0 {
                output_sample_r = output_sample_r * wet + input_sample_r * (1.0 - wet);
            }
            crate::noise::xorshift(&mut self.noise.left);
            crate::noise::xorshift(&mut self.noise.right);
            if precision.is_single() {
                crate::noise::dither(&mut input_sample_l, self.noise.left, 5.5e-36);
                crate::noise::dither(&mut input_sample_r, self.noise.right, 5.5e-36);
            }
            *left_sample = output_sample_l;
            *right_sample = output_sample_r;
        }
    }
}
