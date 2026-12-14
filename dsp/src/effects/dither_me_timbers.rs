//! DitherMeTimbers · Airwindows (MIT)
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("DitherMeTimbers", "rsdmtb", &[]).with_latency(1);

#[derive(Debug, Default)]
struct State {
    noise_shaping_l: f64,
    noise_shaping_r: f64,
    last_sample_l: f64,
    last_sample2_l: f64,
    last_sample_r: f64,
    last_sample2_r: f64,
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        _sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let input_sample_l: f64 = *left_sample * 8388608.0;
            let input_sample_r: f64 = *right_sample * 8388608.0;
            let mut output_sample_l: f64;
            let mut output_sample_r: f64;
            self.last_sample_l -= self.noise_shaping_l * 0.125;
            self.last_sample_r -= self.noise_shaping_r * 0.125;
            if self.last_sample_l + self.last_sample_l >= input_sample_l + self.last_sample2_l {
                output_sample_l = f64::floor(self.last_sample_l);
            } else {
                output_sample_l = f64::floor(self.last_sample_l + 1.0);
            }
            if self.last_sample_r + self.last_sample_r >= input_sample_r + self.last_sample2_r {
                output_sample_r = f64::floor(self.last_sample_r);
            } else {
                output_sample_r = f64::floor(self.last_sample_r + 1.0);
            }
            self.last_sample2_l = self.last_sample_l;
            self.last_sample_l = input_sample_l;
            self.last_sample2_r = self.last_sample_r;
            self.last_sample_r = input_sample_r;
            self.noise_shaping_l += output_sample_l;
            self.noise_shaping_l -= self.last_sample_l;
            self.noise_shaping_r += output_sample_r;
            self.noise_shaping_r -= self.last_sample_r;
            if output_sample_l > 8388600.0 {
                output_sample_l = 8388600.0;
                self.noise_shaping_l *= 0.5;
            }
            if output_sample_r > 8388600.0 {
                output_sample_r = 8388600.0;
                self.noise_shaping_r *= 0.5;
            }
            if output_sample_l < -8388600.0 {
                output_sample_l = -8388600.0;
                self.noise_shaping_l *= 0.5;
            }
            if output_sample_r < -8388600.0 {
                output_sample_r = -8388600.0;
                self.noise_shaping_r *= 0.5;
            }
            *left_sample = output_sample_l / 8388608.0;
            *right_sample = output_sample_r / 8388608.0;
        }
    }
}
