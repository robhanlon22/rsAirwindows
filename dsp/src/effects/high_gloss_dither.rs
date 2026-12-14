//! HighGlossDither · Airwindows (MIT)
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("HighGlossDither", "rshgdh", &[]);

#[derive(Debug)]
struct State {
    position: i32,
    flip: bool,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            position: 99999999,
            flip: false,
            noise: crate::noise::Stereo::default(),
        }
    }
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
        let mut hotbin_a: i32;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            input_sample_l *= 8388608.0;
            input_sample_r *= 8388608.0;
            self.position = i32::wrapping_add(self.position, 1);
            hotbin_a = i32::wrapping_mul(self.position, self.position);
            hotbin_a %= 170003;
            hotbin_a = i32::wrapping_mul(hotbin_a, hotbin_a);
            hotbin_a %= 17011;
            hotbin_a = i32::wrapping_mul(hotbin_a, hotbin_a);
            hotbin_a %= 1709;
            hotbin_a = i32::wrapping_mul(hotbin_a, hotbin_a);
            hotbin_a %= 173;
            hotbin_a = i32::wrapping_mul(hotbin_a, hotbin_a);
            hotbin_a %= 17;
            hotbin_a = (f64::from(hotbin_a) * (0.0635)) as i32;
            if self.flip {
                hotbin_a = -hotbin_a;
            }
            input_sample_l += f64::from(hotbin_a);
            input_sample_r += f64::from(hotbin_a);
            input_sample_l = f64::floor(input_sample_l);
            input_sample_r = f64::floor(input_sample_r);
            self.flip = !self.flip;
            input_sample_l /= 8388608.0;
            input_sample_r /= 8388608.0;
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
