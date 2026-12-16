//! DigitalBlack · Airwindows (MIT)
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
    was_negative_l: bool,
    zero_cross_l: i32,
    gateroller_l: f64,
    was_negative_r: bool,
    zero_cross_r: i32,
    gateroller_r: f64,
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_thresh, control_dry_wet] = params;
        let overallscale = math::scale(sample_rate);
        let threshold = f64::powf(f64::from(control_thresh), 4.0) / 3.0 + 0.00018;
        let release: f64 = 0.0064 / overallscale;
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*left_sample, *right_sample);
            let [mut input_sample_l, mut input_sample_r] = dry;
            if input_sample_l > 0.0 {
                if self.was_negative_l {
                    self.zero_cross_l = 0;
                }
                self.was_negative_l = false;
            } else {
                self.zero_cross_l = i32::wrapping_add(self.zero_cross_l, 1);
                self.was_negative_l = true;
            }
            if input_sample_r > 0.0 {
                if self.was_negative_r {
                    self.zero_cross_r = 0;
                }
                self.was_negative_r = false;
            } else {
                self.zero_cross_r = i32::wrapping_add(self.zero_cross_r, 1);
                self.was_negative_r = true;
            }
            if self.zero_cross_l > 6000 {
                self.zero_cross_l = 6000;
            }
            if self.zero_cross_r > 6000 {
                self.zero_cross_r = 6000;
            }
            if f64::abs(input_sample_l) > threshold {
                if self.gateroller_l < f64::from(self.zero_cross_l) {
                    self.gateroller_l = f64::from(self.zero_cross_l);
                }
            } else {
                self.gateroller_l -= release;
            }
            if f64::abs(input_sample_r) > threshold {
                if self.gateroller_r < f64::from(self.zero_cross_r) {
                    self.gateroller_r = f64::from(self.zero_cross_r);
                }
            } else {
                self.gateroller_r -= release;
            }
            if self.gateroller_l < 0.0 {
                self.gateroller_l = 0.0;
            }
            if self.gateroller_r < 0.0 {
                self.gateroller_r = 0.0;
            }
            let mut gate: f64 = 1.0;
            if self.gateroller_l < 1.0 {
                gate = self.gateroller_l;
            }
            let mut bridgerectifier: f64 = 1.0 - f64::cos(f64::abs(input_sample_l));
            if input_sample_l > 0.0 {
                input_sample_l = input_sample_l * gate + bridgerectifier * (1.0 - gate);
            } else {
                input_sample_l = input_sample_l * gate - bridgerectifier * (1.0 - gate);
            }
            if gate == 0.0 && f64::abs(input_sample_l * 3.0) < threshold {
                input_sample_l = 0.0;
            }
            gate = 1.0;
            if self.gateroller_r < 1.0 {
                gate = self.gateroller_r;
            }
            bridgerectifier = 1.0 - f64::cos(f64::abs(input_sample_r));
            if input_sample_r > 0.0 {
                input_sample_r = input_sample_r * gate + bridgerectifier * (1.0 - gate);
            } else {
                input_sample_r = input_sample_r * gate - bridgerectifier * (1.0 - gate);
            }
            if gate == 0.0 && f64::abs(input_sample_r * 3.0) < threshold {
                input_sample_r = 0.0;
            }
            let mixed = math::mix(dry, [input_sample_l, input_sample_r], wet);
            [*left_sample, *right_sample] = self.noise.output(mixed, precision);
        }
    }
}
