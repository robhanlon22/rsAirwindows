//! StudioTan · Airwindows (MIT)
use crate::{Descriptor, Kernel, Menu, Parameter};

const MODES: Menu = Menu::new(&["ST 24", "DMT 24", "NJAD 24", "ST 16", "DMT 16", "NJAD 16"]);

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "StudioTan",
    "rsstan",
    &[Parameter::new("Quantzr", 0.0).menu(MODES)],
);

#[derive(Debug)]
struct State {
    byn_l: [f64; 13],
    noise_shaping_l: f64,
    last_sample_l: f64,
    last_sample2_l: f64,
    byn_r: [f64; 13],
    noise_shaping_r: f64,
    last_sample_r: f64,
    last_sample2_r: f64,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            byn_l: [0.0; 13],
            noise_shaping_l: 0.0,
            last_sample_l: 0.0,
            last_sample2_l: 0.0,
            byn_r: [0.0; 13],
            noise_shaping_r: 0.0,
            last_sample_r: 0.0,
            last_sample2_r: 0.0,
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
        let control_quantzr = params[0];
        let mut highres: bool = true;
        let mut brightfloor: bool = true;
        let mut benford: bool = true;
        let mut cutbins: bool;
        match MODES.index(control_quantzr) {
            0 => {
                benford = false;
            }
            1 => {
                benford = false;
                brightfloor = false;
            }
            2 => {}
            3 => {
                benford = false;
                highres = false;
            }
            4 => {
                benford = false;
                brightfloor = false;
                highres = false;
            }
            5 => {
                highres = false;
            }
            _ => {}
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let mut input_sample_l: f64;
            let output_sample_l: f64;
            let dry_sample_l: f64;
            let mut input_sample_r: f64;
            let output_sample_r: f64;
            let dry_sample_r: f64;
            if highres {
                input_sample_l = *left_sample * 8388608.0;
                input_sample_r = *right_sample * 8388608.0;
            } else {
                input_sample_l = *left_sample * 32768.0;
                input_sample_r = *right_sample * 32768.0;
            }
            if benford {
                dry_sample_l = input_sample_l;
                dry_sample_r = input_sample_r;
                input_sample_l -= self.noise_shaping_l;
                input_sample_r -= self.noise_shaping_r;
                cutbins = false;
                let mut benfordize = f64::floor(input_sample_l);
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
                let mut hotbin_a: i32 = f64::floor(benfordize) as i32;
                let mut total_a: f64 = 0.0;
                if hotbin_a > 0 && hotbin_a < 10 {
                    self.byn_l[hotbin_a as usize] += 1.0;
                    if self.byn_l[hotbin_a as usize] > 982.0 {
                        cutbins = true;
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
                let mut hotbin_b: i32 = f64::floor(benfordize) as i32;
                let mut total_b: f64 = 0.0;
                if hotbin_b > 0 && hotbin_b < 10 {
                    self.byn_l[hotbin_b as usize] += 1.0;
                    if self.byn_l[hotbin_b as usize] > 982.0 {
                        cutbins = true;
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
                if total_a < total_b {
                    self.byn_l[hotbin_a as usize] += 1.0;
                    output_sample_l = f64::floor(input_sample_l);
                } else {
                    self.byn_l[hotbin_b as usize] += 1.0;
                    output_sample_l = f64::floor(input_sample_l + 1.0);
                }
                if cutbins {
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
                cutbins = false;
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
                    if self.byn_r[hotbin_a as usize] > 982.0 {
                        cutbins = true;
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
                    if self.byn_r[hotbin_b as usize] > 982.0 {
                        cutbins = true;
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
                if total_a < total_b {
                    self.byn_r[hotbin_a as usize] += 1.0;
                    output_sample_r = f64::floor(input_sample_r);
                } else {
                    self.byn_r[hotbin_b as usize] += 1.0;
                    output_sample_r = f64::floor(input_sample_r + 1.0);
                }
                if cutbins {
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
            } else {
                if brightfloor {
                    self.last_sample_l -= self.noise_shaping_l * 0.8;
                    self.last_sample_r -= self.noise_shaping_r * 0.8;
                    if self.last_sample_l + self.last_sample_l
                        <= input_sample_l + self.last_sample2_l
                    {
                        output_sample_l = f64::floor(self.last_sample_l);
                    } else {
                        output_sample_l = f64::floor(self.last_sample_l + 1.0);
                    }
                    if self.last_sample_r + self.last_sample_r
                        <= input_sample_r + self.last_sample2_r
                    {
                        output_sample_r = f64::floor(self.last_sample_r);
                    } else {
                        output_sample_r = f64::floor(self.last_sample_r + 1.0);
                    }
                } else {
                    self.last_sample_l -= self.noise_shaping_l * 0.11;
                    self.last_sample_r -= self.noise_shaping_r * 0.11;
                    if self.last_sample_l + self.last_sample_l
                        >= input_sample_l + self.last_sample2_l
                    {
                        output_sample_l = f64::floor(self.last_sample_l);
                    } else {
                        output_sample_l = f64::floor(self.last_sample_l + 1.0);
                    }
                    if self.last_sample_r + self.last_sample_r
                        >= input_sample_r + self.last_sample2_r
                    {
                        output_sample_r = f64::floor(self.last_sample_r);
                    } else {
                        output_sample_r = f64::floor(self.last_sample_r + 1.0);
                    }
                }
                self.noise_shaping_l += output_sample_l;
                self.noise_shaping_l -= self.last_sample_l;
                self.last_sample2_l = self.last_sample_l;
                self.last_sample_l = input_sample_l;
                self.noise_shaping_r += output_sample_r;
                self.noise_shaping_r -= self.last_sample_r;
                self.last_sample2_r = self.last_sample_r;
                self.last_sample_r = input_sample_r;
            }
            let noise_suppress_l = f64::abs(input_sample_l);
            if self.noise_shaping_l > noise_suppress_l {
                self.noise_shaping_l = noise_suppress_l;
            }
            if self.noise_shaping_l < -noise_suppress_l {
                self.noise_shaping_l = -noise_suppress_l;
            }
            let noise_suppress_r = f64::abs(input_sample_r);
            if self.noise_shaping_r > noise_suppress_r {
                self.noise_shaping_r = noise_suppress_r;
            }
            if self.noise_shaping_r < -noise_suppress_r {
                self.noise_shaping_r = -noise_suppress_r;
            }
            let mut iron_bar_l: f64;
            let mut iron_bar_r: f64;
            if highres {
                iron_bar_l = output_sample_l / 8388608.0;
                iron_bar_r = output_sample_r / 8388608.0;
            } else {
                iron_bar_l = output_sample_l / 32768.0;
                iron_bar_r = output_sample_r / 32768.0;
            }
            iron_bar_l = iron_bar_l.clamp(-1.0, 1.0);
            iron_bar_r = iron_bar_r.clamp(-1.0, 1.0);
            *left_sample = iron_bar_l;
            *right_sample = iron_bar_r;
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
        let control_quantzr = params[0];
        let mut highres: bool = true;
        let mut brightfloor: bool = true;
        let mut benford: bool = true;
        let mut cutbins: bool;
        match MODES.index(control_quantzr) {
            0 => {
                benford = false;
            }
            1 => {
                benford = false;
                brightfloor = false;
            }
            2 => {}
            3 => {
                benford = false;
                highres = false;
            }
            4 => {
                benford = false;
                brightfloor = false;
                highres = false;
            }
            5 => {
                highres = false;
            }
            _ => {}
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let mut input_sample_l: f64;
            let output_sample_l: f64;
            let dry_sample_l: f64;
            let mut input_sample_r: f64;
            let output_sample_r: f64;
            let dry_sample_r: f64;
            if highres {
                input_sample_l = *left_sample * 8388608.0;
                input_sample_r = *right_sample * 8388608.0;
            } else {
                input_sample_l = *left_sample * 32768.0;
                input_sample_r = *right_sample * 32768.0;
            }
            if benford {
                dry_sample_l = input_sample_l;
                dry_sample_r = input_sample_r;
                input_sample_l -= self.noise_shaping_l;
                input_sample_r -= self.noise_shaping_r;
                cutbins = false;
                let mut benfordize = f64::floor(input_sample_l);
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
                let mut hotbin_a: i32 = f64::floor(benfordize) as i32;
                let mut total_a: f64 = 0.0;
                if hotbin_a > 0 && hotbin_a < 10 {
                    self.byn_l[hotbin_a as usize] += 1.0;
                    if self.byn_l[hotbin_a as usize] > 982.0 {
                        cutbins = true;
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
                let mut hotbin_b: i32 = f64::floor(benfordize) as i32;
                let mut total_b: f64 = 0.0;
                if hotbin_b > 0 && hotbin_b < 10 {
                    self.byn_l[hotbin_b as usize] += 1.0;
                    if self.byn_l[hotbin_b as usize] > 982.0 {
                        cutbins = true;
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
                if total_a < total_b {
                    self.byn_l[hotbin_a as usize] += 1.0;
                    output_sample_l = f64::floor(input_sample_l);
                } else {
                    self.byn_l[hotbin_b as usize] += 1.0;
                    output_sample_l = f64::floor(input_sample_l + 1.0);
                }
                if cutbins {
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
                cutbins = false;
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
                    if self.byn_r[hotbin_a as usize] > 982.0 {
                        cutbins = true;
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
                    if self.byn_r[hotbin_b as usize] > 982.0 {
                        cutbins = true;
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
                if total_a < total_b {
                    self.byn_r[hotbin_a as usize] += 1.0;
                    output_sample_r = f64::floor(input_sample_r);
                } else {
                    self.byn_r[hotbin_b as usize] += 1.0;
                    output_sample_r = f64::floor(input_sample_r + 1.0);
                }
                if cutbins {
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
            } else {
                if brightfloor {
                    self.last_sample_l -= self.noise_shaping_l * 0.8;
                    self.last_sample_r -= self.noise_shaping_r * 0.8;
                    if self.last_sample_l + self.last_sample_l
                        <= input_sample_l + self.last_sample2_l
                    {
                        output_sample_l = f64::floor(self.last_sample_l);
                    } else {
                        output_sample_l = f64::floor(self.last_sample_l + 1.0);
                    }
                    if self.last_sample_r + self.last_sample_r
                        <= input_sample_r + self.last_sample2_r
                    {
                        output_sample_r = f64::floor(self.last_sample_r);
                    } else {
                        output_sample_r = f64::floor(self.last_sample_r + 1.0);
                    }
                } else {
                    self.last_sample_l -= self.noise_shaping_l * 0.11;
                    self.last_sample_r -= self.noise_shaping_r * 0.11;
                    if self.last_sample_l + self.last_sample_l
                        >= input_sample_l + self.last_sample2_l
                    {
                        output_sample_l = f64::floor(self.last_sample_l);
                    } else {
                        output_sample_l = f64::floor(self.last_sample_l + 1.0);
                    }
                    if self.last_sample_r + self.last_sample_r
                        >= input_sample_r + self.last_sample2_r
                    {
                        output_sample_r = f64::floor(self.last_sample_r);
                    } else {
                        output_sample_r = f64::floor(self.last_sample_r + 1.0);
                    }
                }
                self.noise_shaping_l += output_sample_l;
                self.noise_shaping_l -= self.last_sample_l;
                self.last_sample2_l = self.last_sample_l;
                self.last_sample_l = input_sample_l;
                self.noise_shaping_r += output_sample_r;
                self.noise_shaping_r -= self.last_sample_r;
                self.last_sample2_r = self.last_sample_r;
                self.last_sample_r = input_sample_r;
            }
            let noise_suppress_l = f64::abs(input_sample_l);
            if self.noise_shaping_l > noise_suppress_l {
                self.noise_shaping_l = noise_suppress_l;
            }
            if self.noise_shaping_l < -noise_suppress_l {
                self.noise_shaping_l = -noise_suppress_l;
            }
            let noise_suppress_r = f64::abs(input_sample_r);
            if self.noise_shaping_r > noise_suppress_r {
                self.noise_shaping_r = noise_suppress_r;
            }
            if self.noise_shaping_r < -noise_suppress_r {
                self.noise_shaping_r = -noise_suppress_r;
            }
            let mut iron_bar_l: f32;
            let mut iron_bar_r: f32;
            if highres {
                iron_bar_l = (output_sample_l / 8388608.0) as f32;
                iron_bar_r = (output_sample_r / 8388608.0) as f32;
            } else {
                iron_bar_l = (output_sample_l / 32768.0) as f32;
                iron_bar_r = (output_sample_r / 32768.0) as f32;
            }
            if f64::from(iron_bar_l) > 1.0 {
                iron_bar_l = 1.0f32;
            }
            if f64::from(iron_bar_l) < -1.0 {
                iron_bar_l = -1.0f32;
            }
            if f64::from(iron_bar_r) > 1.0 {
                iron_bar_r = 1.0f32;
            }
            if f64::from(iron_bar_r) < -1.0 {
                iron_bar_r = -1.0f32;
            }
            *left_sample = f64::from(iron_bar_l);
            *right_sample = f64::from(iron_bar_r);
        }
    }
}
