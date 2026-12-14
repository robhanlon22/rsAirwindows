//! NaturalizeDither · Airwindows (MIT)
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("NaturalizeDither", "rsndth", &[]);

#[derive(Debug)]
struct State {
    byn_l: [f64; 13],
    byn_r: [f64; 13],
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            byn_l: [0.0; 13],
            byn_r: [0.0; 13],
            noise: crate::noise::Stereo::default(),
        };
        state.byn_l[0] = 1000.0;
        state.byn_l[1] = 301.0;
        state.byn_l[2] = 176.0;
        state.byn_l[3] = 125.0;
        state.byn_l[4] = 97.0;
        state.byn_l[5] = 79.0;
        state.byn_l[6] = 67.0;
        state.byn_l[7] = 58.0;
        state.byn_l[8] = 51.0;
        state.byn_l[9] = 46.0;
        state.byn_l[10] = 1000.0;
        state.byn_r[0] = 1000.0;
        state.byn_r[1] = 301.0;
        state.byn_r[2] = 176.0;
        state.byn_r[3] = 125.0;
        state.byn_r[4] = 97.0;
        state.byn_r[5] = 79.0;
        state.byn_r[6] = 67.0;
        state.byn_r[7] = 58.0;
        state.byn_r[8] = 51.0;
        state.byn_r[9] = 46.0;
        state.byn_r[10] = 1000.0;
        state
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
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut benfordize: f64;
        let mut hotbin_a: i32;
        let mut hotbin_b: i32;
        let mut total_a: f64;
        let mut total_b: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            input_sample_l *= 8388608.0;
            input_sample_r *= 8388608.0;
            if input_sample_l > 0.0 {
                input_sample_l += 0.3333333333;
            }
            if input_sample_l < 0.0 {
                input_sample_l -= 0.3333333333;
            }
            input_sample_l += f64::from(self.noise.left) / crate::noise::UINT_MAX * 0.6666666666;
            if input_sample_r > 0.0 {
                input_sample_r += 0.3333333333;
            }
            if input_sample_r < 0.0 {
                input_sample_r -= 0.3333333333;
            }
            input_sample_r += f64::from(self.noise.right) / crate::noise::UINT_MAX * 0.6666666666;
            benfordize = f64::floor(input_sample_l);
            while benfordize.is_finite() && benfordize >= 1.0 {
                benfordize /= 10.0;
            }
            if benfordize < 1.0 {
                benfordize *= 10.0;
            }
            if benfordize < 1.0 {
                benfordize *= 10.0;
            }
            hotbin_a = f64::floor(benfordize) as i32;
            total_a = 0.0;
            if hotbin_a > 0 && hotbin_a < 10 {
                self.byn_l[hotbin_a as usize] += 1.0;
                total_a += 301.0 - self.byn_l[1];
                total_a += 176.0 - self.byn_l[2];
                total_a += 125.0 - self.byn_l[3];
                total_a += 97.0 - self.byn_l[4];
                total_a += 79.0 - self.byn_l[5];
                total_a += 67.0 - self.byn_l[6];
                total_a += 58.0 - self.byn_l[7];
                total_a += 51.0 - self.byn_l[8];
                total_a += 46.0 - self.byn_l[9];
                self.byn_l[hotbin_a as usize] -= 1.0;
            } else {
                hotbin_a = 10;
            }
            benfordize = f64::ceil(input_sample_l);
            while benfordize.is_finite() && benfordize >= 1.0 {
                benfordize /= 10.0;
            }
            if benfordize < 1.0 {
                benfordize *= 10.0;
            }
            if benfordize < 1.0 {
                benfordize *= 10.0;
            }
            hotbin_b = f64::floor(benfordize) as i32;
            total_b = 0.0;
            if hotbin_b > 0 && hotbin_b < 10 {
                self.byn_l[hotbin_b as usize] += 1.0;
                total_b += 301.0 - self.byn_l[1];
                total_b += 176.0 - self.byn_l[2];
                total_b += 125.0 - self.byn_l[3];
                total_b += 97.0 - self.byn_l[4];
                total_b += 79.0 - self.byn_l[5];
                total_b += 67.0 - self.byn_l[6];
                total_b += 58.0 - self.byn_l[7];
                total_b += 51.0 - self.byn_l[8];
                total_b += 46.0 - self.byn_l[9];
                self.byn_l[hotbin_b as usize] -= 1.0;
            } else {
                hotbin_b = 10;
            }
            if total_a < total_b {
                self.byn_l[hotbin_a as usize] += 1.0;
                input_sample_l = f64::floor(input_sample_l);
            } else {
                self.byn_l[hotbin_b as usize] += 1.0;
                input_sample_l = f64::ceil(input_sample_l);
            }

            total_a = 1.0;
            self.byn_l[1] /= total_a;
            self.byn_l[2] /= total_a;
            self.byn_l[3] /= total_a;
            self.byn_l[4] /= total_a;
            self.byn_l[5] /= total_a;
            self.byn_l[6] /= total_a;
            self.byn_l[7] /= total_a;
            self.byn_l[8] /= total_a;
            self.byn_l[9] /= total_a;
            self.byn_l[10] /= 2.0;
            benfordize = f64::floor(input_sample_r);
            while benfordize.is_finite() && benfordize >= 1.0 {
                benfordize /= 10.0;
            }
            if benfordize < 1.0 {
                benfordize *= 10.0;
            }
            if benfordize < 1.0 {
                benfordize *= 10.0;
            }
            hotbin_a = f64::floor(benfordize) as i32;
            total_a = 0.0;
            if hotbin_a > 0 && hotbin_a < 10 {
                self.byn_r[hotbin_a as usize] += 1.0;
                total_a += 301.0 - self.byn_r[1];
                total_a += 176.0 - self.byn_r[2];
                total_a += 125.0 - self.byn_r[3];
                total_a += 97.0 - self.byn_r[4];
                total_a += 79.0 - self.byn_r[5];
                total_a += 67.0 - self.byn_r[6];
                total_a += 58.0 - self.byn_r[7];
                total_a += 51.0 - self.byn_r[8];
                total_a += 46.0 - self.byn_r[9];
                self.byn_r[hotbin_a as usize] -= 1.0;
            } else {
                hotbin_a = 10;
            }
            benfordize = f64::ceil(input_sample_r);
            while benfordize.is_finite() && benfordize >= 1.0 {
                benfordize /= 10.0;
            }
            if benfordize < 1.0 {
                benfordize *= 10.0;
            }
            if benfordize < 1.0 {
                benfordize *= 10.0;
            }
            hotbin_b = f64::floor(benfordize) as i32;
            total_b = 0.0;
            if hotbin_b > 0 && hotbin_b < 10 {
                self.byn_r[hotbin_b as usize] += 1.0;
                total_b += 301.0 - self.byn_r[1];
                total_b += 176.0 - self.byn_r[2];
                total_b += 125.0 - self.byn_r[3];
                total_b += 97.0 - self.byn_r[4];
                total_b += 79.0 - self.byn_r[5];
                total_b += 67.0 - self.byn_r[6];
                total_b += 58.0 - self.byn_r[7];
                total_b += 51.0 - self.byn_r[8];
                total_b += 46.0 - self.byn_r[9];
                self.byn_r[hotbin_b as usize] -= 1.0;
            } else {
                hotbin_b = 10;
            }
            if total_a < total_b {
                self.byn_r[hotbin_a as usize] += 1.0;
                input_sample_r = f64::floor(input_sample_r);
            } else {
                self.byn_r[hotbin_b as usize] += 1.0;
                input_sample_r = f64::ceil(input_sample_r);
            }

            total_a = 1.0;
            self.byn_r[1] /= total_a;
            self.byn_r[2] /= total_a;
            self.byn_r[3] /= total_a;
            self.byn_r[4] /= total_a;
            self.byn_r[5] /= total_a;
            self.byn_r[6] /= total_a;
            self.byn_r[7] /= total_a;
            self.byn_r[8] /= total_a;
            self.byn_r[9] /= total_a;
            self.byn_r[10] /= 2.0;
            input_sample_l /= 8388608.0;
            input_sample_r /= 8388608.0;
            crate::noise::xorshift(&mut self.noise.left);
            crate::noise::xorshift(&mut self.noise.right);
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
