//! Swell · Airwindows (MIT)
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

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
    swell_l: f64,
    swell_r: f64,
    louder_l: bool,
    louder_r: bool,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_thresh, control_swell, control_dry_wet] = params;
        let overallscale = math::scale(sample_rate);
        let threshold_on = f64::powf(f64::from(control_thresh), 2.0) * f64::from(control_swell);
        let speed_on = f64::powf(f64::from(control_swell), 2.0) * 0.001 / overallscale;
        let threshold_off: f64 = threshold_on * f64::from(control_swell);
        let speed_off: f64 = f64::from(control_swell.sin()) * 0.01 / overallscale;
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*left_sample, *right_sample);
            let [mut input_sample_l, mut input_sample_r] = dry;
            if f64::abs(input_sample_l) > threshold_on && !self.louder_l {
                self.louder_l = true;
            }
            if f64::abs(input_sample_l) < threshold_off && self.louder_l {
                self.louder_l = false;
            }
            if self.louder_l {
                self.swell_l = self.swell_l * (1.0 - speed_on) + speed_on;
            } else {
                self.swell_l *= 1.0 - speed_off;
            }
            input_sample_l *= self.swell_l;
            if f64::abs(input_sample_r) > threshold_on && !self.louder_r {
                self.louder_r = true;
            }
            if f64::abs(input_sample_r) < threshold_off && self.louder_r {
                self.louder_r = false;
            }
            if self.louder_r {
                self.swell_r = self.swell_r * (1.0 - speed_on) + speed_on;
            } else {
                self.swell_r *= 1.0 - speed_off;
            }
            input_sample_r *= self.swell_r;
            let mixed = math::mix(dry, [input_sample_l, input_sample_r], wet);
            [*left_sample, *right_sample] = self.noise.output(mixed, precision);
        }
    }
}
