//! Dubly3 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Dubly3",
    "rsdblx",
    &[
        Parameter::new("Input", 0.5),
        Parameter::new("Tilt", 0.5),
        Parameter::new("Shape", 0.5),
        Parameter::new("Output", 0.5),
    ],
);

#[derive(Debug)]
struct State {
    iir_enc_l: f64,
    iir_dec_l: f64,
    comp_enc_l: f64,
    comp_dec_l: f64,
    avg_enc_l: f64,
    avg_dec_l: f64,
    iir_enc_r: f64,
    iir_dec_r: f64,
    comp_enc_r: f64,
    comp_dec_r: f64,
    avg_enc_r: f64,
    avg_dec_r: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            iir_enc_l: 0.0,
            iir_dec_l: 0.0,
            comp_enc_l: 1.0,
            comp_dec_l: 1.0,
            avg_enc_l: 0.0,
            avg_dec_l: 0.0,
            iir_enc_r: 0.0,
            iir_dec_r: 0.0,
            comp_enc_r: 1.0,
            comp_dec_r: 1.0,
            avg_enc_r: 0.0,
            avg_dec_r: 0.0,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_input, control_tilt, control_shape, control_output] = params;
        let overallscale = crate::math::scale(sample_rate);
        let input_gain = f64::powf(f64::from(control_input) * 2.0, 2.0);
        let dubly_amount = f64::from(control_tilt) * 2.0;
        let mut outly_amount: f64 = (1.0 - f64::from(control_tilt)) * -2.0;
        if outly_amount < -1.0 {
            outly_amount = -1.0;
        }
        let iir_enc_freq: f64 = (1.0 - f64::from(control_shape)) / overallscale;
        let iir_dec_freq = f64::from(control_shape) / overallscale;
        let output_gain = f64::from(control_output) * 2.0;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            if input_gain != 1.0 {
                input_sample_l *= input_gain;
                input_sample_r *= input_gain;
            }
            self.iir_enc_l = self.iir_enc_l * (1.0 - iir_enc_freq) + input_sample_l * iir_enc_freq;
            let mut high_part: f64 = (input_sample_l - self.iir_enc_l) * 2.848;
            high_part += self.avg_enc_l;
            self.avg_enc_l = (input_sample_l - self.iir_enc_l) * 1.152;
            high_part = high_part.clamp(-1.0, 1.0);
            let mut dubly = f64::abs(high_part);
            if dubly > 0.0 {
                let adjust: f64 = f64::ln(1.0 + 255.0 * dubly) / 2.40823996531;
                if adjust > 0.0 {
                    dubly /= adjust;
                }
                self.comp_enc_l = self.comp_enc_l * (1.0 - iir_enc_freq) + dubly * iir_enc_freq;
                input_sample_l += high_part * self.comp_enc_l * dubly_amount;
            }
            self.iir_enc_r = self.iir_enc_r * (1.0 - iir_enc_freq) + input_sample_r * iir_enc_freq;
            high_part = (input_sample_r - self.iir_enc_r) * 2.848;
            high_part += self.avg_enc_r;
            self.avg_enc_r = (input_sample_r - self.iir_enc_r) * 1.152;
            high_part = high_part.clamp(-1.0, 1.0);
            dubly = f64::abs(high_part);
            if dubly > 0.0 {
                let adjust: f64 = f64::ln(1.0 + 255.0 * dubly) / 2.40823996531;
                if adjust > 0.0 {
                    dubly /= adjust;
                }
                self.comp_enc_r = self.comp_enc_r * (1.0 - iir_enc_freq) + dubly * iir_enc_freq;
                input_sample_r += high_part * self.comp_enc_r * dubly_amount;
            }
            input_sample_l = input_sample_l.clamp(-1.57079633, 1.57079633);
            input_sample_l = f64::sin(input_sample_l);
            input_sample_r = input_sample_r.clamp(-1.57079633, 1.57079633);
            input_sample_r = f64::sin(input_sample_r);
            self.iir_dec_l = self.iir_dec_l * (1.0 - iir_dec_freq) + input_sample_l * iir_dec_freq;
            high_part = (input_sample_l - self.iir_dec_l) * 2.628;
            high_part += self.avg_dec_l;
            self.avg_dec_l = (input_sample_l - self.iir_dec_l) * 1.372;
            high_part = high_part.clamp(-1.0, 1.0);
            dubly = f64::abs(high_part);
            if dubly > 0.0 {
                let adjust: f64 = f64::ln(1.0 + 255.0 * dubly) / 2.40823996531;
                if adjust > 0.0 {
                    dubly /= adjust;
                }
                self.comp_dec_l = self.comp_dec_l * (1.0 - iir_dec_freq) + dubly * iir_dec_freq;
                input_sample_l += high_part * self.comp_dec_l * outly_amount;
            }
            self.iir_dec_r = self.iir_dec_r * (1.0 - iir_dec_freq) + input_sample_r * iir_dec_freq;
            high_part = (input_sample_r - self.iir_dec_r) * 2.628;
            high_part += self.avg_dec_r;
            self.avg_dec_r = (input_sample_r - self.iir_dec_r) * 1.372;
            high_part = high_part.clamp(-1.0, 1.0);
            dubly = f64::abs(high_part);
            if dubly > 0.0 {
                let adjust: f64 = f64::ln(1.0 + 255.0 * dubly) / 2.40823996531;
                if adjust > 0.0 {
                    dubly /= adjust;
                }
                self.comp_dec_r = self.comp_dec_r * (1.0 - iir_dec_freq) + dubly * iir_dec_freq;
                input_sample_r += high_part * self.comp_dec_r * outly_amount;
            }
            if output_gain != 1.0 {
                input_sample_l *= output_gain;
                input_sample_r *= output_gain;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
