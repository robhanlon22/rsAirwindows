//! SpatializeDither · Airwindows (MIT)
use crate::{noise::RESOLUTIONS, Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "SpatializeDither",
    "rssdtr",
    &[
        Parameter::new("Quant", 1.0).menu(RESOLUTIONS),
        Parameter::new("DeRez", 0.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    contingent_err_l: f64,
    contingent_err_r: f64,
    flip: bool,
    noise: crate::noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_quant, control_de_rez] = params;
        let mut contingent_rnd: f64;
        let mut abs_sample: f64;
        let mut contingent: f64;
        let randy_constant: f64 = 1.618033988749895;
        let omega_constant: f64 = 0.5671432904097838;
        let exp_constant: f64 = 0.06598803584531254;
        let mut scale_factor = if RESOLUTIONS.index(control_quant) == 1 {
            8_388_608.0_f32
        } else {
            32_768.0_f32
        };
        let derez: f32 = control_de_rez;
        if f64::from(derez) > 0.0 {
            scale_factor =
                (f64::from(scale_factor) * (f64::powf(1.0 - f64::from(derez), 6.0))) as f32;
        }
        if f64::from(scale_factor) < 0.0001 {
            scale_factor = 0.0001f32;
        }
        let mut out_scale: f32 = scale_factor;
        if f64::from(out_scale) < 8.0 {
            out_scale = 8.0f32;
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            input_sample_l *= f64::from(scale_factor);
            input_sample_r *= f64::from(scale_factor);
            if input_sample_l > 0.0 {
                input_sample_l += 0.383;
            }
            if input_sample_l < 0.0 {
                input_sample_l -= 0.383;
            }
            if input_sample_r > 0.0 {
                input_sample_r += 0.383;
            }
            if input_sample_r < 0.0 {
                input_sample_r -= 0.383;
            }
            contingent_rnd = f64::from(self.noise.left) / crate::noise::UINT_MAX;
            crate::noise::xorshift(&mut self.noise.left);
            contingent_rnd += f64::from(self.noise.left) / crate::noise::UINT_MAX - 1.0;
            contingent_rnd *= randy_constant;
            contingent_rnd -= self.contingent_err_l * omega_constant;
            abs_sample = f64::abs(input_sample_l);
            self.contingent_err_l = abs_sample - f64::floor(abs_sample);
            contingent = self.contingent_err_l * 2.0;
            if contingent > 1.0 {
                contingent = (-contingent + 2.0) * omega_constant + exp_constant;
            } else {
                contingent = contingent * omega_constant + exp_constant;
            }
            if self.flip {
                contingent_rnd = contingent_rnd * (1.0 - contingent) + contingent + 0.5;
            } else {
                contingent_rnd = contingent_rnd * (1.0 - contingent) - contingent + 0.5;
            }
            input_sample_l += contingent_rnd * contingent;
            input_sample_l = f64::floor(input_sample_l);
            contingent_rnd = f64::from(self.noise.right) / crate::noise::UINT_MAX;
            crate::noise::xorshift(&mut self.noise.right);
            contingent_rnd += f64::from(self.noise.right) / crate::noise::UINT_MAX - 1.0;
            contingent_rnd *= randy_constant;
            contingent_rnd -= self.contingent_err_r * omega_constant;
            abs_sample = f64::abs(input_sample_r);
            self.contingent_err_r = abs_sample - f64::floor(abs_sample);
            contingent = self.contingent_err_r * 2.0;
            if contingent > 1.0 {
                contingent = (-contingent + 2.0) * omega_constant + exp_constant;
            } else {
                contingent = contingent * omega_constant + exp_constant;
            }
            if self.flip {
                contingent_rnd = contingent_rnd * (1.0 - contingent) + contingent + 0.5;
            } else {
                contingent_rnd = contingent_rnd * (1.0 - contingent) - contingent + 0.5;
            }
            input_sample_r += contingent_rnd * contingent;
            input_sample_r = f64::floor(input_sample_r);
            self.flip = !self.flip;
            input_sample_l /= f64::from(out_scale);
            input_sample_r /= f64::from(out_scale);
            crate::noise::xorshift(&mut self.noise.left);
            crate::noise::xorshift(&mut self.noise.right);
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
