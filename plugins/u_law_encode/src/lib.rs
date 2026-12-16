//! uLawEncode · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

#[derive(Debug)]
struct State {
    noise: noise::Stereo,
    noisesource_l: i32,
    noisesource_r: i32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            noise: noise::Stereo::default(),
            noisesource_l: 0,
            noisesource_r: 850010,
        }
    }
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_gain, control_dry_wet] = params;
        let gain = f64::from(control_gain);
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let mut input_sample_l: f64 = *left_sample;
            let mut input_sample_r: f64 = *right_sample;
            input_sample_l = noise::residue(input_sample_l, &mut self.noisesource_l);
            input_sample_r = noise::residue(input_sample_r, &mut self.noisesource_r);
            let dry = [input_sample_l, input_sample_r];
            if gain != 1.0 {
                input_sample_l *= gain;
                input_sample_r *= gain;
            }
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            if input_sample_l > 0.0 {
                input_sample_l = f64::ln(1.0 + 255.0 * f64::abs(input_sample_l)) / f64::ln(256.0);
            }
            if input_sample_l < 0.0 {
                input_sample_l = -f64::ln(1.0 + 255.0 * f64::abs(input_sample_l)) / f64::ln(256.0);
            }
            if input_sample_r > 0.0 {
                input_sample_r = f64::ln(1.0 + 255.0 * f64::abs(input_sample_r)) / f64::ln(256.0);
            }
            if input_sample_r < 0.0 {
                input_sample_r = -f64::ln(1.0 + 255.0 * f64::abs(input_sample_r)) / f64::ln(256.0);
            }
            let mixed = math::mix(dry, [input_sample_l, input_sample_r], wet);
            [*left_sample, *right_sample] = self.noise.output(mixed, precision);
        }
    }
}
