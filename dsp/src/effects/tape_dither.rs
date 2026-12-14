//! TapeDither · Airwindows (MIT)
use crate::{noise::RESOLUTIONS, Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "TapeDither",
    "rstdth",
    &[
        Parameter::new("Quant", 1.0).menu(RESOLUTIONS),
        Parameter::new("DeRez", 0.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    previous_dither1_l: f64,
    previous_dither2_l: f64,
    previous_dither3_l: f64,
    previous_dither4_l: f64,
    previous_dither1_r: f64,
    previous_dither2_r: f64,
    previous_dither3_r: f64,
    previous_dither4_r: f64,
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
        let mut current_dither_l: f64;
        let mut current_dither_r: f64;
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
            let mut input_sample_l: f64 = *left_sample;
            let mut input_sample_r: f64 = *right_sample;
            input_sample_l = crate::noise::denormal(input_sample_l, self.noise.left);
            crate::noise::xorshift(&mut self.noise.left);
            input_sample_r = crate::noise::denormal(input_sample_r, self.noise.right);
            crate::noise::xorshift(&mut self.noise.right);
            input_sample_l *= f64::from(scale_factor);
            input_sample_r *= f64::from(scale_factor);
            current_dither_l = f64::from(self.noise.left) / crate::noise::UINT_MAX;
            current_dither_r = f64::from(self.noise.right) / crate::noise::UINT_MAX;
            input_sample_l += current_dither_l;
            input_sample_r += current_dither_r;
            input_sample_l -= self.previous_dither4_l;
            input_sample_r -= self.previous_dither4_r;
            input_sample_l = f64::floor(input_sample_l);
            input_sample_r = f64::floor(input_sample_r);
            self.previous_dither4_l = self.previous_dither3_l;
            self.previous_dither3_l = self.previous_dither2_l;
            self.previous_dither2_l = self.previous_dither1_l;
            self.previous_dither1_l = current_dither_l;
            self.previous_dither4_r = self.previous_dither3_r;
            self.previous_dither3_r = self.previous_dither2_r;
            self.previous_dither2_r = self.previous_dither1_r;
            self.previous_dither1_r = current_dither_r;
            input_sample_l /= f64::from(out_scale);
            input_sample_r /= f64::from(out_scale);
            crate::noise::xorshift(&mut self.noise.left);
            crate::noise::xorshift(&mut self.noise.right);
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
