//! Remap · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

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

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_remap, control_output, control_dry_wet] = params;
        let drive = f64::from(control_remap) * 0.5;
        let gain: f64 = (drive + 0.2) * 8.0;
        let out = f64::from(control_output);
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*left_sample, *right_sample);
            let [mut input_sample_l, mut input_sample_r] = dry;
            let mut gaintrim_l = f64::abs(input_sample_l);
            let mut gaintrim_r = f64::abs(input_sample_r);
            let mut bridgerectifier_l: f64 = gaintrim_l * gain;
            let mut bridgerectifier_r: f64 = gaintrim_r * gain;
            if gaintrim_l > 1.0 {
                gaintrim_l = 1.0;
            } else {
                gaintrim_l *= gaintrim_l;
            }
            if gaintrim_r > 1.0 {
                gaintrim_r = 1.0;
            } else {
                gaintrim_r *= gaintrim_r;
            }
            if input_sample_l > 1.57079633 {
                bridgerectifier_l = 1.0 - (1.0 - f64::sin(bridgerectifier_l));
            } else {
                bridgerectifier_l = f64::sin(bridgerectifier_l);
            }
            if input_sample_r > 1.57079633 {
                bridgerectifier_r = 1.0 - (1.0 - f64::sin(bridgerectifier_r));
            } else {
                bridgerectifier_r = f64::sin(bridgerectifier_r);
            }
            if input_sample_l > 0.0 {
                input_sample_l -= bridgerectifier_l * gaintrim_l * drive;
            } else {
                input_sample_l += bridgerectifier_l * gaintrim_l * drive;
            }
            if input_sample_r > 0.0 {
                input_sample_r -= bridgerectifier_r * gaintrim_r * drive;
            } else {
                input_sample_r += bridgerectifier_r * gaintrim_r * drive;
            }
            if out < 1.0 {
                input_sample_l *= out;
                input_sample_r *= out;
            }
            let mixed = math::mix(dry, [input_sample_l, input_sample_r], wet);
            [*left_sample, *right_sample] = self.noise.output(mixed, precision);
        }
    }
}
