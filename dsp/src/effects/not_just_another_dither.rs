//! NotJustAnotherDither · Airwindows (MIT)
use crate::{noise::RESOLUTIONS, Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "NotJustAnotherDither",
    "rsnjad",
    &[
        Parameter::new("Quant", 1.0).menu(RESOLUTIONS),
        Parameter::new("DeRez", 0.0),
    ],
);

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

impl Kernel<2> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_quant, control_de_rez] = params;
        let mut scale_factor = if RESOLUTIONS.index(control_quant) == 1 {
            8_388_608.0_f32
        } else {
            32_768.0_f32
        };
        let derez: f32 = control_de_rez;
        if f64::from(derez) > 0.0 {
            scale_factor =
                (f64::from(scale_factor) * (f64::powf(1.0 - f64::from(derez), 6.0))) as f32;
        }
        if f64::from(scale_factor) < 0.0001 {
            scale_factor = 0.0001f32;
        }
        let mut out_scale: f32 = scale_factor;
        if f64::from(out_scale) < 8.0 {
            out_scale = 8.0f32;
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let mut input_sample_l: f64 = *left_sample;
            let mut input_sample_r: f64 = *right_sample;
            input_sample_l = crate::noise::denormal(input_sample_l, self.noise.left);
            crate::noise::xorshift(&mut self.noise.left);
            input_sample_r = crate::noise::denormal(input_sample_r, self.noise.right);
            crate::noise::xorshift(&mut self.noise.right);
            input_sample_l *= f64::from(scale_factor);
            input_sample_r *= f64::from(scale_factor);
            let mut cutbins_l: bool;
            cutbins_l = false;
            let mut cutbins_r: bool;
            cutbins_r = false;
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            input_sample_l -= self.noise_shaping_l;
            input_sample_r -= self.noise_shaping_r;
            let mut benfordize = f64::floor(input_sample_l);
            while benfordize.is_finite() && benfordize >= 1.0 {
                benfordize /= 10.0;
            }
            while benfordize < 1.0 && benfordize > 1e-07 {
                benfordize *= 10.0;
            }
            let mut hotbin_a: i32;
            hotbin_a = f64::floor(benfordize) as i32;
            let mut total_a: f64 = 0.0;
            if hotbin_a > 0 && hotbin_a < 10 {
                self.byn_l[hotbin_a as usize] += 1.0;
                if self.byn_l[hotbin_a as usize] > 982.0 {
                    cutbins_l = true;
                }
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
            while benfordize < 1.0 && benfordize > 1e-07 {
                benfordize *= 10.0;
            }
            let mut hotbin_b: i32;
            hotbin_b = f64::floor(benfordize) as i32;
            let mut total_b: f64 = 0.0;
            if hotbin_b > 0 && hotbin_b < 10 {
                self.byn_l[hotbin_b as usize] += 1.0;
                if self.byn_l[hotbin_b as usize] > 982.0 {
                    cutbins_l = true;
                }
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

            let output_sample_l: f64 = if total_a < total_b {
                self.byn_l[hotbin_a as usize] += 1.0;
                f64::floor(input_sample_l)
            } else {
                self.byn_l[hotbin_b as usize] += 1.0;
                f64::floor(input_sample_l + 1.0)
            };
            if cutbins_l {
                self.byn_l[1] *= 0.99;
                self.byn_l[2] *= 0.99;
                self.byn_l[3] *= 0.99;
                self.byn_l[4] *= 0.99;
                self.byn_l[5] *= 0.99;
                self.byn_l[6] *= 0.99;
                self.byn_l[7] *= 0.99;
                self.byn_l[8] *= 0.99;
                self.byn_l[9] *= 0.99;
                self.byn_l[10] *= 0.99;
            }
            self.noise_shaping_l += output_sample_l - dry_sample_l;
            if self.noise_shaping_l > f64::abs(input_sample_l) {
                self.noise_shaping_l = f64::abs(input_sample_l);
            }
            if self.noise_shaping_l < -f64::abs(input_sample_l) {
                self.noise_shaping_l = -f64::abs(input_sample_l);
            }
            benfordize = f64::floor(input_sample_r);
            while benfordize.is_finite() && benfordize >= 1.0 {
                benfordize /= 10.0;
            }
            while benfordize < 1.0 && benfordize > 1e-07 {
                benfordize *= 10.0;
            }
            hotbin_a = f64::floor(benfordize) as i32;
            total_a = 0.0;
            if hotbin_a > 0 && hotbin_a < 10 {
                self.byn_r[hotbin_a as usize] += 1.0;
                if self.byn_r[hotbin_a as usize] > 982.0 {
                    cutbins_r = true;
                }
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
            while benfordize < 1.0 && benfordize > 1e-07 {
                benfordize *= 10.0;
            }
            hotbin_b = f64::floor(benfordize) as i32;
            total_b = 0.0;
            if hotbin_b > 0 && hotbin_b < 10 {
                self.byn_r[hotbin_b as usize] += 1.0;
                if self.byn_r[hotbin_b as usize] > 982.0 {
                    cutbins_r = true;
                }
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

            let output_sample_r: f64 = if total_a < total_b {
                self.byn_r[hotbin_a as usize] += 1.0;
                f64::floor(input_sample_r)
            } else {
                self.byn_r[hotbin_b as usize] += 1.0;
                f64::floor(input_sample_r + 1.0)
            };
            if cutbins_r {
                self.byn_r[1] *= 0.99;
                self.byn_r[2] *= 0.99;
                self.byn_r[3] *= 0.99;
                self.byn_r[4] *= 0.99;
                self.byn_r[5] *= 0.99;
                self.byn_r[6] *= 0.99;
                self.byn_r[7] *= 0.99;
                self.byn_r[8] *= 0.99;
                self.byn_r[9] *= 0.99;
                self.byn_r[10] *= 0.99;
            }
            self.noise_shaping_r += output_sample_r - dry_sample_r;
            if self.noise_shaping_r > f64::abs(input_sample_r) {
                self.noise_shaping_r = f64::abs(input_sample_r);
            }
            if self.noise_shaping_r < -f64::abs(input_sample_r) {
                self.noise_shaping_r = -f64::abs(input_sample_r);
            }
            input_sample_l = output_sample_l / f64::from(out_scale);
            input_sample_r = output_sample_r / f64::from(out_scale);
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
