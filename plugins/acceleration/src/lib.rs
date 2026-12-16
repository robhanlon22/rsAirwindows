//! Acceleration · Airwindows (MIT)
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
    ata_last_out_l: f64,
    s1_l: f64,
    s2_l: f64,
    s3_l: f64,
    o1_l: f64,
    o2_l: f64,
    o3_l: f64,
    m1_l: f64,
    m2_l: f64,
    ata_last_out_r: f64,
    s1_r: f64,
    s2_r: f64,
    s3_r: f64,
    o1_r: f64,
    o2_r: f64,
    o3_r: f64,
    m1_r: f64,
    m2_r: f64,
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
        let &[control_limit, control_dry_wet] = params;
        let overallscale = math::scale(sample_rate);
        let intensity = f64::powf(f64::from(control_limit), 3.0) * (32.0 / overallscale);
        let wet = f64::from(control_dry_wet);
        let mut sense_l: f64;
        let mut smooth_l: f64;
        let mut sense_r: f64;
        let mut smooth_r: f64;
        let mut accumulator_sample: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*left_sample, *right_sample);
            let [mut input_sample_l, mut input_sample_r] = dry;
            self.s3_l = self.s2_l;
            self.s2_l = self.s1_l;
            self.s1_l = input_sample_l;
            smooth_l = (self.s3_l + self.s2_l + self.s1_l) / 3.0;
            self.m1_l = (self.s1_l - self.s2_l) * ((self.s1_l - self.s2_l) / 1.3);
            self.m2_l = (self.s2_l - self.s3_l) * ((self.s1_l - self.s2_l) / 1.3);
            sense_l = f64::abs(self.m1_l - self.m2_l);
            sense_l *= intensity * intensity;
            self.o3_l = self.o2_l;
            self.o2_l = self.o1_l;
            self.o1_l = sense_l;
            if self.o2_l > sense_l {
                sense_l = self.o2_l;
            }
            if self.o3_l > sense_l {
                sense_l = self.o3_l;
            }
            self.s3_r = self.s2_r;
            self.s2_r = self.s1_r;
            self.s1_r = input_sample_r;
            smooth_r = (self.s3_r + self.s2_r + self.s1_r) / 3.0;
            self.m1_r = (self.s1_r - self.s2_r) * ((self.s1_r - self.s2_r) / 1.3);
            self.m2_r = (self.s2_r - self.s3_r) * ((self.s1_r - self.s2_r) / 1.3);
            sense_r = f64::abs(self.m1_r - self.m2_r);
            sense_r *= intensity * intensity;
            self.o3_r = self.o2_r;
            self.o2_r = self.o1_r;
            self.o1_r = sense_r;
            if self.o2_r > sense_r {
                sense_r = self.o2_r;
            }
            if self.o3_r > sense_r {
                sense_r = self.o3_r;
            }
            if sense_l > 1.0 {
                sense_l = 1.0;
            }
            if sense_r > 1.0 {
                sense_r = 1.0;
            }
            input_sample_l *= 1.0 - sense_l;
            input_sample_r *= 1.0 - sense_r;
            input_sample_l += smooth_l * sense_l;
            input_sample_r += smooth_r * sense_r;
            sense_l /= 2.0;
            sense_r /= 2.0;
            accumulator_sample = self.ata_last_out_l * sense_l + input_sample_l * (1.0 - sense_l);
            self.ata_last_out_l = input_sample_l;
            input_sample_l = accumulator_sample;
            accumulator_sample = self.ata_last_out_r * sense_r + input_sample_r * (1.0 - sense_r);
            self.ata_last_out_r = input_sample_r;
            input_sample_r = accumulator_sample;
            let mixed = math::mix(dry, [input_sample_l, input_sample_r], wet);
            [*left_sample, *right_sample] = self.noise.output(mixed, precision);
        }
    }
}
