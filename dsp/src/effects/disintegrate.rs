//! Disintegrate · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Disintegrate",
    "rsdisi",
    &[
        Parameter::new("Top dB", 0.5).linear(60.0, 140.0),
        Parameter::new("BufSize", 0.5),
        Parameter::new("Layers", 0.2),
        Parameter::new("Filter", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

const DSC_BUF_MAX: i32 = 180;

// Record the gain with each delay tap. Rescale only the taps actually read,
// preserving the original bits when Top dB and sample rate stay constant.
#[derive(Debug, Clone, Copy)]
struct Tap {
    value: f64,
    scale: f64,
}

impl Tap {
    const EMPTY: Self = Self {
        value: 0.0,
        scale: 1.0,
    };

    fn read(self, scale: f64) -> f64 {
        if self.scale == scale {
            self.value
        } else {
            (self.value / self.scale) * scale
        }
    }
}

#[derive(Debug)]
struct State {
    d_ba_l: Box<[[Tap; 22]]>,
    d_ba_pos_l: [f64; 22],
    d_ba_pos_bl: [f64; 22],
    d_ba_xl: [i32; 22],
    out_filter_l: f64,
    filter_scale: f64,
    d_ba_r: Box<[[Tap; 22]]>,
    d_ba_pos_r: [f64; 22],
    d_ba_pos_br: [f64; 22],
    d_ba_xr: [i32; 22],
    out_filter_r: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        Self {
            d_ba_l: crate::buffer(
                old.as_deref_mut().map(|s| &mut s.d_ba_l),
                [Tap::EMPTY; 22],
                185,
            ),
            d_ba_pos_l: [0.0; 22],
            d_ba_pos_bl: [0.0; 22],
            d_ba_xl: [1; 22],
            out_filter_l: 0.0,
            filter_scale: 1.0,
            d_ba_r: crate::buffer(old.map(|s| &mut s.d_ba_r), [Tap::EMPTY; 22], 185),
            d_ba_pos_r: [0.0; 22],
            d_ba_pos_br: [0.0; 22],
            d_ba_xr: [1; 22],
            out_filter_r: 0.0,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_top_d_b, control_buf_size, control_layers, control_filter, control_dry_wet] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let refd_b: f64 = 60.0 + f64::from(control_top_d_b) * 80.0;
        let topd_b: f64 = 6.4e-08 * f64::powf(10.0, refd_b / 20.0) * overallscale;
        if self.filter_scale != topd_b {
            self.out_filter_l = (self.out_filter_l / self.filter_scale) * topd_b;
            self.out_filter_r = (self.out_filter_r / self.filter_scale) * topd_b;
            self.filter_scale = topd_b;
        }
        let dsc_buf: i32 = (f64::from(control_buf_size) * f64::from(DSC_BUF_MAX - 1) + 1.0) as i32;
        let layers: i32 = (f64::from(control_layers) * 20.0) as i32;
        let mut f = f64::powf(f64::from(control_filter), 2.0);
        let boost: f64 = 1.0 + f / f64::from(layers + 1);
        if f == 0.0 {
            f = 1e-06;
        }
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            input_sample_l *= topd_b;
            input_sample_r *= topd_b;
            {
                let mut x: i32 = 0;
                while x < layers {
                    input_sample_l *= boost;
                    input_sample_l = input_sample_l.clamp(-0.222, 0.222);
                    self.d_ba_l[self.d_ba_xl[x as usize] as usize][x as usize] = Tap {
                        value: input_sample_l,
                        scale: topd_b,
                    };
                    self.d_ba_pos_l[x as usize] *= 1.0 - f;
                    self.d_ba_pos_l[x as usize] += self.d_ba_pos_bl[x as usize] * f;
                    self.d_ba_pos_bl[x as usize] *= 1.0 - f;
                    self.d_ba_pos_bl[x as usize] +=
                        f64::abs(input_sample_l * (input_sample_l * 0.25 - 0.5) * f);
                    let mut d_bdly: i32 =
                        f64::floor(self.d_ba_pos_l[x as usize] * f64::from(dsc_buf)) as i32;
                    let d_bi: f64 =
                        self.d_ba_pos_l[x as usize] * f64::from(dsc_buf) - f64::from(d_bdly);
                    input_sample_l = self.d_ba_l[(self.d_ba_xl[x as usize] - d_bdly
                        + (if self.d_ba_xl[x as usize] - d_bdly < 0 {
                            dsc_buf
                        } else {
                            0
                        })) as usize][x as usize]
                        .read(topd_b)
                        * (1.0 - d_bi);
                    d_bdly += 1;
                    input_sample_l += self.d_ba_l[(self.d_ba_xl[x as usize] - d_bdly
                        + (if self.d_ba_xl[x as usize] - d_bdly < 0 {
                            dsc_buf
                        } else {
                            0
                        })) as usize][x as usize]
                        .read(topd_b)
                        * d_bi;
                    self.d_ba_xl[x as usize] += 1;
                    if self.d_ba_xl[x as usize] < 0 || self.d_ba_xl[x as usize] >= dsc_buf {
                        self.d_ba_xl[x as usize] = 0;
                    }
                    x += 1;
                }
            }
            {
                let mut x: i32 = 0;
                while x < layers {
                    input_sample_r *= boost;
                    input_sample_r = input_sample_r.clamp(-0.222, 0.222);
                    self.d_ba_r[self.d_ba_xr[x as usize] as usize][x as usize] = Tap {
                        value: input_sample_r,
                        scale: topd_b,
                    };
                    self.d_ba_pos_r[x as usize] *= 1.0 - f;
                    self.d_ba_pos_r[x as usize] += self.d_ba_pos_br[x as usize] * f;
                    self.d_ba_pos_br[x as usize] *= 1.0 - f;
                    self.d_ba_pos_br[x as usize] +=
                        f64::abs(input_sample_r * (input_sample_r * 0.25 - 0.5) * f);
                    let mut d_bdly: i32 =
                        f64::floor(self.d_ba_pos_r[x as usize] * f64::from(dsc_buf)) as i32;
                    let d_bi: f64 =
                        self.d_ba_pos_r[x as usize] * f64::from(dsc_buf) - f64::from(d_bdly);
                    input_sample_r = self.d_ba_r[(self.d_ba_xr[x as usize] - d_bdly
                        + (if self.d_ba_xr[x as usize] - d_bdly < 0 {
                            dsc_buf
                        } else {
                            0
                        })) as usize][x as usize]
                        .read(topd_b)
                        * (1.0 - d_bi);
                    d_bdly += 1;
                    input_sample_r += self.d_ba_r[(self.d_ba_xr[x as usize] - d_bdly
                        + (if self.d_ba_xr[x as usize] - d_bdly < 0 {
                            dsc_buf
                        } else {
                            0
                        })) as usize][x as usize]
                        .read(topd_b)
                        * d_bi;
                    self.d_ba_xr[x as usize] += 1;
                    if self.d_ba_xr[x as usize] < 0 || self.d_ba_xr[x as usize] >= dsc_buf {
                        self.d_ba_xr[x as usize] = 0;
                    }
                    x += 1;
                }
            }
            self.out_filter_l *= f;
            self.out_filter_l += input_sample_l * (1.0 - f);
            input_sample_l = self.out_filter_l;
            input_sample_l /= topd_b;
            input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
            self.out_filter_r *= f;
            self.out_filter_r += input_sample_r * (1.0 - f);
            input_sample_r = self.out_filter_r;
            input_sample_r /= topd_b;
            input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn top_db_step_preserves_filter_and_delay_levels() {
        for layers in [0.0, 0.05] {
            let mut state = State::default();
            let mut left = [1.0; 256];
            let mut right = [-1.0; 256];
            state.render(
                crate::Precision::Double,
                44100.0,
                &[1.0, 1.0, layers, 0.7, 1.0],
                &mut left,
                &mut right,
            );
            let previous = [left[255], right[255]];
            // With no layers, hold the output filter. With one layer, read
            // buffered audio almost directly while the delay time stays put.
            let filter = if layers == 0.0 { 1.0 } else { 0.0 };
            let mut l = [0.0];
            let mut r = [0.0];
            state.render(
                crate::Precision::Double,
                44100.0,
                &[0.0, 1.0, layers, filter, 1.0],
                &mut l,
                &mut r,
            );
            assert!(previous[0] > 0.3 && previous[1] < -0.3);
            assert!((l[0] - previous[0]).abs() < 1e-12);
            assert!((r[0] - previous[1]).abs() < 1e-12);
        }
    }
}
