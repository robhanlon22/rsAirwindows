//! AutoPan · Airwindows (MIT)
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

#[derive(Debug)]
struct State {
    rate_val: f64,
    oldfpd: f64,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            rate_val: 3.0,
            oldfpd: 429496.7295,
            noise: noise::Stereo::default(),
        }
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[
            control_rate_val,
            control_phase,
            control_wide,
            control_dry_wet,
        ] = params;
        let overallscale = math::scale(sample_rate);
        let drift = f64::powf(f64::from(control_rate_val), 4.0) * 0.01 / overallscale;
        let offset: f64 = std::f64::consts::PI + f64::from(control_phase) * 6.283185307179586;
        let panlaw: f64 = 1.0 - f64::powf(f64::from(control_wide), 2.0);
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*left_sample, *right_sample);
            let [mut input_sample_l, mut input_sample_r] = dry;
            self.rate_val += self.oldfpd * drift;
            if self.rate_val > 6.283185307179586 {
                self.rate_val = 0.0;
                self.oldfpd = 0.4294967295 + f64::from(self.noise.left) * 6.18e-11;
            } else if self.rate_val < 0.0 {
                self.rate_val = 6.283185307179586;
                self.oldfpd = 0.4294967295 + f64::from(self.noise.left) * 6.18e-11;
            }
            input_sample_l *= f64::sin(self.rate_val) + 1.0;
            input_sample_r *= f64::sin(self.rate_val + offset) + 1.0;
            let mid: f64 = (input_sample_l + input_sample_r) * panlaw;
            let side: f64 = input_sample_l - input_sample_r;
            input_sample_l = (mid + side) / 4.0;
            input_sample_r = (mid - side) / 4.0;
            let mixed = math::mix(dry, [input_sample_l, input_sample_r], wet);
            [*left_sample, *right_sample] = self.noise.output(mixed, precision);
        }
    }
}
