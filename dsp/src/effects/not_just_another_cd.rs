//! NotJustAnotherCD · Airwindows (MIT)
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("NotJustAnotherCD", "rsnjac", &[]);

#[derive(Debug)]
struct State {
    byn_l: [f64; 13],
    byn_r: [f64; 13],
    noise_shaping_l: f64,
    noise_shaping_r: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            byn_l: [0.0; 13],
            byn_r: [0.0; 13],
            noise_shaping_l: 0.0,
            noise_shaping_r: 0.0,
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
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        if precision.is_single() {
            return self.render_single(_sample_rate, params, left, right);
        }
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut benfordize: f64;
        let mut hotbin_a: i32;
        let mut hotbin_b: i32;
        let mut total_a: f64;
        let mut total_b: f64;
        let mut dry_sample_l: f64;
        let mut dry_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            dry_sample_l = input_sample_l;
            dry_sample_r = input_sample_r;
            input_sample_l -= self.noise_shaping_l;
            input_sample_r -= self.noise_shaping_r;
            input_sample_l *= 32768.0;
            input_sample_r *= 32768.0;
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
            if benfordize < 1.0 {
                benfordize *= 10.0;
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
            if benfordize < 1.0 {
                benfordize *= 10.0;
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
            if benfordize < 1.0 {
                benfordize *= 10.0;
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
            if benfordize < 1.0 {
                benfordize *= 10.0;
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
            input_sample_l /= 32768.0;
            input_sample_r /= 32768.0;
            self.noise_shaping_l += input_sample_l - dry_sample_l;
            self.noise_shaping_r += input_sample_r - dry_sample_r;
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
        _params: &[f32],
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
        let mut dry_sample_l: f32;
        let mut dry_sample_r: f32;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            dry_sample_l = input_sample_l as f32;
            dry_sample_r = input_sample_r as f32;
            input_sample_l -= self.noise_shaping_l;
            input_sample_r -= self.noise_shaping_r;
            input_sample_l *= 32768.0;
            input_sample_r *= 32768.0;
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
            if benfordize < 1.0 {
                benfordize *= 10.0;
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
            if benfordize < 1.0 {
                benfordize *= 10.0;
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
            if benfordize < 1.0 {
                benfordize *= 10.0;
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
            if benfordize < 1.0 {
                benfordize *= 10.0;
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
            input_sample_l /= 32768.0;
            input_sample_r /= 32768.0;
            self.noise_shaping_l += input_sample_l - f64::from(dry_sample_l);
            self.noise_shaping_r += input_sample_r - f64::from(dry_sample_r);
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
