//! TapeDustFix · Airwindows (MIT)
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
    b_l: [f64; 11],
    f_l: [f64; 11],
    b_r: [f64; 11],
    f_r: [f64; 11],
    fp_flip: bool,
    noise: noise::Stereo,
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
        let &[control_dust, control_dry_wet] = params;
        let r_range = f64::powf(f64::from(control_dust), 2.0) * 5.0;
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*left_sample, *right_sample);
            let [mut input_sample_l, mut input_sample_r] = dry;
            self.b_l[10] = self.b_l[9];
            self.b_l[9] = self.b_l[8];
            self.b_l[8] = self.b_l[7];
            self.b_l[7] = self.b_l[6];
            self.b_l[6] = self.b_l[5];
            self.b_l[5] = self.b_l[4];
            self.b_l[4] = self.b_l[3];
            self.b_l[3] = self.b_l[2];
            self.b_l[2] = self.b_l[1];
            self.b_l[1] = self.b_l[0];
            self.b_l[0] = input_sample_l;
            self.b_r[10] = self.b_r[9];
            self.b_r[9] = self.b_r[8];
            self.b_r[8] = self.b_r[7];
            self.b_r[7] = self.b_r[6];
            self.b_r[6] = self.b_r[5];
            self.b_r[5] = self.b_r[4];
            self.b_r[4] = self.b_r[3];
            self.b_r[3] = self.b_r[2];
            self.b_r[2] = self.b_r[1];
            self.b_r[1] = self.b_r[0];
            self.b_r[0] = input_sample_r;
            input_sample_l = f64::from(self.noise.left) / noise::UINT_MAX;
            input_sample_r = f64::from(self.noise.right) / noise::UINT_MAX;
            let r_depth_l: f64 = input_sample_l * r_range + r_range * 0.4 + 1.0;
            let r_depth_r: f64 = input_sample_r * r_range + r_range * 0.4 + 1.0;
            input_sample_l *= (1.0 - f64::abs(self.b_l[0] - self.b_l[1])) * r_range * 0.002;
            input_sample_r *= (1.0 - f64::abs(self.b_r[0] - self.b_r[1])) * r_range * 0.002;
            if self.fp_flip {
                input_sample_l = -input_sample_l;
                input_sample_r = -input_sample_r;
            }
            self.fp_flip = !self.fp_flip;
            let mut gain_l: f64 = r_depth_l;
            let mut gain_r: f64 = r_depth_r;
            {
                let mut count: i32 = 0;
                while count < 9 {
                    if gain_l > 1.0 {
                        self.f_l[count as usize] = 1.0;
                        gain_l -= 1.0;
                    } else {
                        self.f_l[count as usize] = gain_l;
                        gain_l = 0.0;
                    }
                    self.f_l[count as usize] /= r_depth_l;
                    if gain_r > 1.0 {
                        self.f_r[count as usize] = 1.0;
                        gain_r -= 1.0;
                    } else {
                        self.f_r[count as usize] = gain_r;
                        gain_r = 0.0;
                    }
                    self.f_r[count as usize] /= r_depth_r;
                    input_sample_l += self.b_l[count as usize] * self.f_l[count as usize];
                    input_sample_r += self.b_r[count as usize] * self.f_r[count as usize];
                    count += 1;
                }
            }
            let mixed = math::mix(dry, [input_sample_l, input_sample_r], wet);
            [*left_sample, *right_sample] = self.noise.output_decorrelated(mixed, precision);
        }
    }
}
