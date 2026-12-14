//! Slew2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Slew2", "rsslw2", &[Parameter::new("Clamping", 0.0)]);

#[derive(Debug)]
struct State {
    lata_last3_sample: f64,
    lata_last2_sample: f64,
    lata_last1_sample: f64,
    lata_halfway_sample: f64,
    lata_half_dry_sample: f64,
    lata_half_diff_sample: f64,
    lata_a: f64,
    lata_b: f64,
    lata_c: f64,
    lata_decay: f64,
    lata_upsample_high_tweak: f64,
    lata_dry_sample: f64,
    lata_diff_sample: f64,
    lata_prev_diff_sample: f64,
    rata_last3_sample: f64,
    rata_last2_sample: f64,
    rata_last1_sample: f64,
    rata_halfway_sample: f64,
    rata_half_dry_sample: f64,
    rata_half_diff_sample: f64,
    rata_a: f64,
    rata_b: f64,
    rata_c: f64,
    rata_decay: f64,
    rata_upsample_high_tweak: f64,
    rata_dry_sample: f64,
    rata_diff_sample: f64,
    rata_prev_diff_sample: f64,
    lata_flip: bool,
    rata_flip: bool,
    last_sample_l: f64,
    last_sample_r: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            lata_last3_sample: 0.0,
            lata_last2_sample: 0.0,
            lata_last1_sample: 0.0,
            lata_halfway_sample: 0.0,
            lata_half_dry_sample: 0.0,
            lata_half_diff_sample: 0.0,
            lata_a: 0.0,
            lata_b: 0.0,
            lata_c: 0.0,
            lata_decay: 0.915965594177219,
            lata_upsample_high_tweak: 0.041421356237309505,
            lata_dry_sample: 0.0,
            lata_diff_sample: 0.0,
            lata_prev_diff_sample: 0.0,
            rata_last3_sample: 0.0,
            rata_last2_sample: 0.0,
            rata_last1_sample: 0.0,
            rata_halfway_sample: 0.0,
            rata_half_dry_sample: 0.0,
            rata_half_diff_sample: 0.0,
            rata_a: 0.0,
            rata_b: 0.0,
            rata_c: 0.0,
            rata_decay: 0.915965594177219,
            rata_upsample_high_tweak: 0.041421356237309505,
            rata_dry_sample: 0.0,
            rata_diff_sample: 0.0,
            rata_prev_diff_sample: 0.0,
            lata_flip: false,
            rata_flip: false,
            last_sample_l: 0.0,
            last_sample_r: 0.0,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_clamping] = params;
        let mut overallscale: f64 = 2.0;
        overallscale /= 44100.0;
        overallscale *= sample_rate;
        let mut clamp: f64;
        let threshold = f64::powf(f64::from(1.0f32 - control_clamping), 4.0) / overallscale;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            self.lata_dry_sample = input_sample_l;
            self.rata_dry_sample = input_sample_r;
            self.lata_halfway_sample = (input_sample_l
                + self.lata_last1_sample
                + (-self.lata_last2_sample + self.lata_last3_sample)
                    * self.lata_upsample_high_tweak)
                / 2.0;
            self.lata_half_dry_sample = self.lata_halfway_sample;
            self.lata_last3_sample = self.lata_last2_sample;
            self.lata_last2_sample = self.lata_last1_sample;
            self.lata_last1_sample = input_sample_l;
            clamp = self.lata_halfway_sample - self.lata_half_dry_sample;
            if clamp > threshold {
                self.lata_halfway_sample = self.last_sample_l + threshold;
            }
            if -clamp > threshold {
                self.lata_halfway_sample = self.last_sample_l - threshold;
            }
            self.last_sample_l = self.lata_halfway_sample;
            self.lata_c = self.lata_halfway_sample - self.lata_half_dry_sample;
            if self.lata_flip {
                self.lata_a *= self.lata_decay;
                self.lata_b *= self.lata_decay;
                self.lata_a += self.lata_c;
                self.lata_b -= self.lata_c;
                self.lata_c = self.lata_a;
            } else {
                self.lata_b *= self.lata_decay;
                self.lata_a *= self.lata_decay;
                self.lata_b += self.lata_c;
                self.lata_a -= self.lata_c;
                self.lata_c = self.lata_b;
            }
            self.lata_half_diff_sample = self.lata_c * self.lata_decay;
            self.lata_flip = !self.lata_flip;
            clamp = input_sample_l - self.last_sample_l;
            if clamp > threshold {
                input_sample_l = self.last_sample_l + threshold;
            }
            if -clamp > threshold {
                input_sample_l = self.last_sample_l - threshold;
            }
            self.last_sample_l = input_sample_l;
            self.lata_c = input_sample_l - self.lata_dry_sample;
            if self.lata_flip {
                self.lata_a *= self.lata_decay;
                self.lata_b *= self.lata_decay;
                self.lata_a += self.lata_c;
                self.lata_b -= self.lata_c;
                self.lata_c = self.lata_a;
            } else {
                self.lata_b *= self.lata_decay;
                self.lata_a *= self.lata_decay;
                self.lata_b += self.lata_c;
                self.lata_a -= self.lata_c;
                self.lata_c = self.lata_b;
            }
            self.lata_diff_sample = self.lata_c * self.lata_decay;
            self.lata_flip = !self.lata_flip;
            input_sample_l = self.lata_dry_sample;
            input_sample_l +=
                (self.lata_diff_sample + self.lata_half_diff_sample + self.lata_prev_diff_sample)
                    / 0.734;
            self.lata_prev_diff_sample = self.lata_diff_sample / 2.0;
            self.rata_halfway_sample = (input_sample_r
                + self.rata_last1_sample
                + (-self.rata_last2_sample + self.rata_last3_sample)
                    * self.rata_upsample_high_tweak)
                / 2.0;
            self.rata_half_dry_sample = self.rata_halfway_sample;
            self.rata_last3_sample = self.rata_last2_sample;
            self.rata_last2_sample = self.rata_last1_sample;
            self.rata_last1_sample = input_sample_r;
            clamp = self.rata_halfway_sample - self.rata_half_dry_sample;
            if clamp > threshold {
                self.rata_halfway_sample = self.last_sample_r + threshold;
            }
            if -clamp > threshold {
                self.rata_halfway_sample = self.last_sample_r - threshold;
            }
            self.last_sample_r = self.rata_halfway_sample;
            self.rata_c = self.rata_halfway_sample - self.rata_half_dry_sample;
            if self.rata_flip {
                self.rata_a *= self.rata_decay;
                self.rata_b *= self.rata_decay;
                self.rata_a += self.rata_c;
                self.rata_b -= self.rata_c;
                self.rata_c = self.rata_a;
            } else {
                self.rata_b *= self.rata_decay;
                self.rata_a *= self.rata_decay;
                self.rata_b += self.rata_c;
                self.rata_a -= self.rata_c;
                self.rata_c = self.rata_b;
            }
            self.rata_half_diff_sample = self.rata_c * self.rata_decay;
            self.rata_flip = !self.rata_flip;
            clamp = input_sample_r - self.last_sample_r;
            if clamp > threshold {
                input_sample_r = self.last_sample_r + threshold;
            }
            if -clamp > threshold {
                input_sample_r = self.last_sample_r - threshold;
            }
            self.last_sample_r = input_sample_r;
            self.rata_c = input_sample_r - self.rata_dry_sample;
            if self.rata_flip {
                self.rata_a *= self.rata_decay;
                self.rata_b *= self.rata_decay;
                self.rata_a += self.rata_c;
                self.rata_b -= self.rata_c;
                self.rata_c = self.rata_a;
            } else {
                self.rata_b *= self.rata_decay;
                self.rata_a *= self.rata_decay;
                self.rata_b += self.rata_c;
                self.rata_a -= self.rata_c;
                self.rata_c = self.rata_b;
            }
            self.rata_diff_sample = self.rata_c * self.rata_decay;
            self.rata_flip = !self.rata_flip;
            input_sample_r = self.rata_dry_sample;
            input_sample_r +=
                (self.rata_diff_sample + self.rata_half_diff_sample + self.rata_prev_diff_sample)
                    / 0.734;
            self.rata_prev_diff_sample = self.rata_diff_sample / 2.0;
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
