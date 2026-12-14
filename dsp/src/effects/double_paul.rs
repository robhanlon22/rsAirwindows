//! DoublePaul · Airwindows (MIT)
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("DoublePaul", "rsdbpa", &[]);

#[derive(Debug, Default)]
struct State {
    b_l: [f64; 11],
    b_r: [f64; 11],
    noise: crate::noise::Stereo,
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
        let mut current_dither_l: f64;
        let mut current_dither_r: f64;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            input_sample_l *= 8388608.0;
            input_sample_r *= 8388608.0;
            self.b_l[9] = self.b_l[8];
            self.b_l[8] = self.b_l[7];
            self.b_l[7] = self.b_l[6];
            self.b_l[6] = self.b_l[5];
            self.b_l[5] = self.b_l[4];
            self.b_l[4] = self.b_l[3];
            self.b_l[3] = self.b_l[2];
            self.b_l[2] = self.b_l[1];
            self.b_l[1] = self.b_l[0];
            self.b_l[0] = f64::from(self.noise.left) / crate::noise::UINT_MAX;
            current_dither_l = self.b_l[0] * 0.061;
            current_dither_l -= self.b_l[1] * 0.11;
            current_dither_l += self.b_l[8] * 0.126;
            current_dither_l -= self.b_l[7] * 0.23;
            current_dither_l += self.b_l[2] * 0.25;
            current_dither_l -= self.b_l[3] * 0.43;
            current_dither_l += self.b_l[6] * 0.5;
            current_dither_l -= self.b_l[5];
            current_dither_l += self.b_l[4];
            input_sample_l += current_dither_l;
            input_sample_l = f64::floor(input_sample_l);
            self.b_r[9] = self.b_r[8];
            self.b_r[8] = self.b_r[7];
            self.b_r[7] = self.b_r[6];
            self.b_r[6] = self.b_r[5];
            self.b_r[5] = self.b_r[4];
            self.b_r[4] = self.b_r[3];
            self.b_r[3] = self.b_r[2];
            self.b_r[2] = self.b_r[1];
            self.b_r[1] = self.b_r[0];
            self.b_r[0] = f64::from(self.noise.right) / crate::noise::UINT_MAX;
            current_dither_r = self.b_r[0] * 0.061;
            current_dither_r -= self.b_r[1] * 0.11;
            current_dither_r += self.b_r[8] * 0.126;
            current_dither_r -= self.b_r[7] * 0.23;
            current_dither_r += self.b_r[2] * 0.25;
            current_dither_r -= self.b_r[3] * 0.43;
            current_dither_r += self.b_r[6] * 0.5;
            current_dither_r -= self.b_r[5];
            current_dither_r += self.b_r[4];
            input_sample_r += current_dither_r;
            input_sample_r = f64::floor(input_sample_r);
            input_sample_l /= 8388608.0;
            input_sample_r /= 8388608.0;
            crate::noise::xorshift(&mut self.noise.left);
            crate::noise::xorshift(&mut self.noise.right);
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
