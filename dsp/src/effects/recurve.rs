//! Recurve · Airwindows (MIT)
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>("Recurve", "rsrecr", &[]);

#[derive(Debug)]
struct State {
    gain: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            gain: 2.0,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            input_sample_l *= 0.5;
            input_sample_r *= 0.5;
            self.gain = self.gain.clamp(0.0078125, 2.0);
            input_sample_l *= self.gain;
            input_sample_r *= self.gain;
            self.gain += f64::sin(if f64::abs(input_sample_l * 4.0) > 1.0 {
                4.0
            } else {
                f64::abs(input_sample_l * 4.0)
            }) * f64::powf(input_sample_l, 4.0);
            self.gain += f64::sin(if f64::abs(input_sample_r * 4.0) > 1.0 {
                4.0
            } else {
                f64::abs(input_sample_r * 4.0)
            }) * f64::powf(input_sample_r, 4.0);
            input_sample_l *= 2.0;
            input_sample_r *= 2.0;
            if input_sample_l > 0.9999 {
                input_sample_l = 0.9999;
            }
            if input_sample_r > 0.9999 {
                input_sample_r = 0.9999;
            }
            if input_sample_l < -0.9999 {
                input_sample_l = -0.9999;
            }
            if input_sample_r < -0.9999 {
                input_sample_r = -0.9999;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
