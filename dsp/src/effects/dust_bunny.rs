//! DustBunny · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("DustBunny", "rsdbny", &[Parameter::new("Bunny", 0.0)]);

#[derive(Debug)]
struct State {
    lata_last3_sample: f32,
    lata_last2_sample: f32,
    lata_last1_sample: f32,
    lata_halfway_sample: f32,
    lata_half_dry_sample: f32,
    lata_half_diff_sample: f32,
    lata_a: f32,
    lata_b: f32,
    lata_c: f32,
    lata_decay: f32,
    lata_upsample_high_tweak: f32,
    lata_dry_sample: f32,
    lata_diff_sample: f32,
    lata_prev_diff_sample: f32,
    rata_last3_sample: f32,
    rata_last2_sample: f32,
    rata_last1_sample: f32,
    rata_halfway_sample: f32,
    rata_half_dry_sample: f32,
    rata_half_diff_sample: f32,
    rata_a: f32,
    rata_b: f32,
    rata_c: f32,
    rata_decay: f32,
    rata_upsample_high_tweak: f32,
    rata_dry_sample: f32,
    rata_diff_sample: f32,
    rata_prev_diff_sample: f32,
    lata_flip: bool,
    rata_flip: bool,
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
            lata_decay: 0.915_965_6_f32,
            lata_upsample_high_tweak: 0.041_421_358_f32,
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
            rata_decay: 0.915_965_6_f32,
            rata_upsample_high_tweak: 0.041_421_358_f32,
            rata_dry_sample: 0.0,
            rata_diff_sample: 0.0,
            rata_prev_diff_sample: 0.0,
            lata_flip: false,
            rata_flip: false,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        if precision.is_single() {
            return self.render_single(_sample_rate, params, left, right);
        }
        let control_bunny = params[0];
        let mut bunny: u32 = (f64::powf(1.255 - f64::from(control_bunny), 5.0) * 1000.0) as u32;
        bunny = u32::wrapping_mul(bunny, bunny);
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            self.lata_dry_sample = input_sample_l as f32;
            self.rata_dry_sample = input_sample_r as f32;
            self.lata_halfway_sample = ((input_sample_l
                + f64::from(self.lata_last1_sample)
                + f64::from(
                    (-self.lata_last2_sample + self.lata_last3_sample)
                        * self.lata_upsample_high_tweak,
                ))
                / 2.0) as f32;
            self.lata_half_dry_sample = self.lata_halfway_sample;
            self.lata_last3_sample = self.lata_last2_sample;
            self.lata_last2_sample = self.lata_last1_sample;
            self.lata_last1_sample = input_sample_l as f32;
            if self.lata_halfway_sample.to_bits() & bunny == 0_u32 {
                self.lata_halfway_sample = 0.0f32;
            }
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
            if input_sample_l.to_bits() as u32 & bunny == 0_u32 {
                input_sample_l = 0.0;
            }
            self.lata_c = (input_sample_l - f64::from(self.lata_dry_sample)) as f32;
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
            input_sample_l = f64::from(self.lata_dry_sample);
            input_sample_l += f64::from(
                self.lata_diff_sample + self.lata_half_diff_sample + self.lata_prev_diff_sample,
            ) / 0.734;
            self.lata_prev_diff_sample = (f64::from(self.lata_diff_sample) / 2.0) as f32;
            self.rata_halfway_sample = ((input_sample_r
                + f64::from(self.rata_last1_sample)
                + f64::from(
                    (-self.rata_last2_sample + self.rata_last3_sample)
                        * self.rata_upsample_high_tweak,
                ))
                / 2.0) as f32;
            self.rata_half_dry_sample = self.rata_halfway_sample;
            self.rata_last3_sample = self.rata_last2_sample;
            self.rata_last2_sample = self.rata_last1_sample;
            self.rata_last1_sample = input_sample_r as f32;
            if self.rata_halfway_sample.to_bits() & bunny == 0_u32 {
                self.rata_halfway_sample = 0.0f32;
            }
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
            if input_sample_r.to_bits() as u32 & bunny == 0_u32 {
                input_sample_r = 0.0;
            }
            self.rata_c = (input_sample_r - f64::from(self.rata_dry_sample)) as f32;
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
            input_sample_r = f64::from(self.rata_dry_sample);
            input_sample_r += f64::from(
                self.rata_diff_sample + self.rata_half_diff_sample + self.rata_prev_diff_sample,
            ) / 0.734;
            self.rata_prev_diff_sample = (f64::from(self.rata_diff_sample) / 2.0) as f32;
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
// This processor has distinct arithmetic in the original float path.
impl State {
    fn render_single(
        &mut self,
        _sample_rate: f64,
        params: &[f32],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let control_bunny = params[0];
        let mut bunny: u32 = (f64::powf(1.255 - f64::from(control_bunny), 5.0) * 1000.0) as u32;
        bunny = u32::wrapping_mul(bunny, bunny);
        let mut input_sample_l: f32;
        let mut input_sample_r: f32;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            input_sample_l = *left_sample as f32;
            input_sample_r = *right_sample as f32;
            if f64::abs(f64::from(input_sample_l)) < 1.18e-23 {
                input_sample_l = (f64::from(self.noise.left) * 1.18e-17) as f32;
            }
            if f64::abs(f64::from(input_sample_r)) < 1.18e-23 {
                input_sample_r = (f64::from(self.noise.right) * 1.18e-17) as f32;
            }
            self.lata_dry_sample = input_sample_l;
            self.rata_dry_sample = input_sample_r;
            self.lata_halfway_sample = (f64::from(
                input_sample_l
                    + self.lata_last1_sample
                    + (-self.lata_last2_sample + self.lata_last3_sample)
                        * self.lata_upsample_high_tweak,
            ) / 2.0) as f32;
            self.lata_half_dry_sample = self.lata_halfway_sample;
            self.lata_last3_sample = self.lata_last2_sample;
            self.lata_last2_sample = self.lata_last1_sample;
            self.lata_last1_sample = input_sample_l;
            if self.lata_halfway_sample.to_bits() & bunny == 0_u32 {
                self.lata_halfway_sample = 0.0f32;
            }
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
            if input_sample_l.to_bits() & bunny == 0_u32 {
                input_sample_l = 0.0f32;
            }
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
            input_sample_l = (f64::from(input_sample_l)
                + (f64::from(
                    self.lata_diff_sample + self.lata_half_diff_sample + self.lata_prev_diff_sample,
                ) / 2.5)) as f32;
            self.lata_prev_diff_sample = (f64::from(self.lata_diff_sample) / 2.0) as f32;
            self.rata_halfway_sample = (f64::from(
                input_sample_r
                    + self.rata_last1_sample
                    + (-self.rata_last2_sample + self.rata_last3_sample)
                        * self.rata_upsample_high_tweak,
            ) / 2.0) as f32;
            self.rata_half_dry_sample = self.rata_halfway_sample;
            self.rata_last3_sample = self.rata_last2_sample;
            self.rata_last2_sample = self.rata_last1_sample;
            self.rata_last1_sample = input_sample_r;
            if self.rata_halfway_sample.to_bits() & bunny == 0_u32 {
                self.rata_halfway_sample = 0.0f32;
            }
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
            if input_sample_r.to_bits() & bunny == 0_u32 {
                input_sample_r = 0.0f32;
            }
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
            input_sample_r = (f64::from(input_sample_r)
                + (f64::from(
                    self.rata_diff_sample + self.rata_half_diff_sample + self.rata_prev_diff_sample,
                ) / 2.5)) as f32;
            self.rata_prev_diff_sample = (f64::from(self.rata_diff_sample) / 2.0) as f32;
            *left_sample = f64::from(input_sample_l);
            *right_sample = f64::from(input_sample_r);
        }
    }
}
