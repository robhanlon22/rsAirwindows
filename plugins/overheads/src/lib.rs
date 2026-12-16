//! Overheads · Airwindows (MIT)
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
    ovh_gain: f64,
    ovh_l: Box<[f64]>,
    ovh_r: Box<[f64]>,
    ovh_count: i32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            noise: noise::Stereo::default(),
            ovh_gain: 1.0,
            ovh_l: vec![0.0; 130].into_boxed_slice(),
            ovh_r: vec![0.0; 130].into_boxed_slice(),
            ovh_count: 0,
        }
    }
}

impl Kernel<3> for State {
    fn reset(&mut self) {
        self.noise = noise::Stereo::default();
        self.ovh_gain = 1.0;
        self.ovh_l.fill(0.0);
        self.ovh_r.fill(0.0);
        self.ovh_count = 0;
    }
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_compr, control_sharp, control_dry_wet] = params;
        let overallscale = math::scale(sample_rate);
        let mut ovh_trim = f64::powf(f64::from(control_compr), 3.0);
        ovh_trim += 1.0;
        ovh_trim *= ovh_trim;
        let offset: i32 =
            (f64::powf(f64::from(control_sharp), 7.0) * 16.0 * overallscale + 1.0) as i32;
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*left_sample, *right_sample);
            let [mut input_sample_l, mut input_sample_r] = dry;
            input_sample_l *= ovh_trim;
            input_sample_r *= ovh_trim;
            self.ovh_count -= 1;
            if self.ovh_count < 0 || self.ovh_count > 128 {
                self.ovh_count = 128;
            }
            self.ovh_l[self.ovh_count as usize] = input_sample_l;
            self.ovh_r[self.ovh_count as usize] = input_sample_r;
            let mut ovh_clamp: f64 = f64::sin(
                f64::abs(
                    input_sample_l
                        - self.ovh_l[(self.ovh_count + offset
                            - (if self.ovh_count + offset > 128 {
                                129
                            } else {
                                0
                            })) as usize],
                ) * (ovh_trim - 1.0)
                    * 64.0,
            );
            self.ovh_gain *= 1.0 - ovh_clamp;
            self.ovh_gain += (1.0 - ovh_clamp) * ovh_clamp;
            ovh_clamp = f64::sin(
                f64::abs(
                    input_sample_r
                        - self.ovh_r[(self.ovh_count + offset
                            - (if self.ovh_count + offset > 128 {
                                129
                            } else {
                                0
                            })) as usize],
                ) * (ovh_trim - 1.0)
                    * 64.0,
            );
            self.ovh_gain *= 1.0 - ovh_clamp;
            self.ovh_gain += (1.0 - ovh_clamp) * ovh_clamp;
            self.ovh_gain = self.ovh_gain.clamp(0.0, 1.0);
            input_sample_l *= self.ovh_gain;
            input_sample_r *= self.ovh_gain;
            let mixed = math::mix(dry, [input_sample_l, input_sample_r], wet);
            [*left_sample, *right_sample] = self.noise.output(mixed, precision);
        }
    }
}
