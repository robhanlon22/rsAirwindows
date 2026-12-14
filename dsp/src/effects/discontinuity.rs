//! Discontinuity · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Discontinuity",
    "rsdisc",
    &[Parameter::new("Top dB", 0.5).linear(70.0, 140.0).unit("dB")],
);

const DSC_BUF: i32 = 90;
#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    d_ba_l: [f64; 95],
    d_ba_pos_l: f64,
    d_ba_xl: i32,
    d_bb_l: [f64; 95],
    d_bb_pos_l: f64,
    d_bb_xl: i32,
    d_bc_l: [f64; 95],
    d_bc_pos_l: f64,
    d_bc_xl: i32,
    d_ba_r: [f64; 95],
    d_ba_pos_r: f64,
    d_ba_xr: i32,
    d_bb_r: [f64; 95],
    d_bb_pos_r: f64,
    d_bb_xr: i32,
    d_bc_r: [f64; 95],
    d_bc_pos_r: f64,
    d_bc_xr: i32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            noise: crate::noise::Stereo::default(),
            d_ba_l: [0.0; 95],
            d_ba_pos_l: 0.0,
            d_ba_xl: 1,
            d_bb_l: [0.0; 95],
            d_bb_pos_l: 0.0,
            d_bb_xl: 1,
            d_bc_l: [0.0; 95],
            d_bc_pos_l: 0.0,
            d_bc_xl: 1,
            d_ba_r: [0.0; 95],
            d_ba_pos_r: 0.0,
            d_ba_xr: 1,
            d_bb_r: [0.0; 95],
            d_bb_pos_r: 0.0,
            d_bb_xr: 1,
            d_bc_r: [0.0; 95],
            d_bc_pos_r: 0.0,
            d_bc_xr: 1,
        }
    }
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_top_d_b] = params;
        let overallscale = crate::math::scale(sample_rate);
        let refd_b = f64::from(control_top_d_b) * 70.0 + 70.0;
        let topd_b: f64 = 7.5e-08 * f64::powf(10.0, refd_b / 20.0) * overallscale;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            input_sample_l *= topd_b;
            input_sample_l = input_sample_l.clamp(-0.222, 0.222);
            self.d_ba_l[self.d_ba_xl as usize] = input_sample_l;
            self.d_ba_pos_l *= 0.5;
            self.d_ba_pos_l += f64::abs(input_sample_l * (input_sample_l * 0.25 - 0.5) * 0.5);
            let mut d_bdly: i32 = f64::floor(self.d_ba_pos_l * f64::from(DSC_BUF)) as i32;
            let mut d_bi: f64 = self.d_ba_pos_l * f64::from(DSC_BUF) - f64::from(d_bdly);
            input_sample_l =
                self.d_ba_l[(self.d_ba_xl - d_bdly).rem_euclid(DSC_BUF) as usize] * (1.0 - d_bi);
            d_bdly += 1;
            input_sample_l +=
                self.d_ba_l[(self.d_ba_xl - d_bdly).rem_euclid(DSC_BUF) as usize] * d_bi;
            self.d_ba_xl += 1;
            if self.d_ba_xl < 0 || self.d_ba_xl >= DSC_BUF {
                self.d_ba_xl = 0;
            }
            self.d_bb_l[self.d_bb_xl as usize] = input_sample_l;
            self.d_bb_pos_l *= 0.5;
            self.d_bb_pos_l += f64::abs(input_sample_l * (input_sample_l * 0.25 - 0.5) * 0.5);
            d_bdly = f64::floor(self.d_bb_pos_l * f64::from(DSC_BUF)) as i32;
            d_bi = self.d_bb_pos_l * f64::from(DSC_BUF) - f64::from(d_bdly);
            input_sample_l =
                self.d_bb_l[(self.d_bb_xl - d_bdly).rem_euclid(DSC_BUF) as usize] * (1.0 - d_bi);
            d_bdly += 1;
            input_sample_l +=
                self.d_bb_l[(self.d_bb_xl - d_bdly).rem_euclid(DSC_BUF) as usize] * d_bi;
            self.d_bb_xl += 1;
            if self.d_bb_xl < 0 || self.d_bb_xl >= DSC_BUF {
                self.d_bb_xl = 0;
            }
            self.d_bc_l[self.d_bc_xl as usize] = input_sample_l;
            self.d_bc_pos_l *= 0.5;
            self.d_bc_pos_l += f64::abs(input_sample_l * (input_sample_l * 0.25 - 0.5) * 0.5);
            d_bdly = f64::floor(self.d_bc_pos_l * f64::from(DSC_BUF)) as i32;
            d_bi = self.d_bc_pos_l * f64::from(DSC_BUF) - f64::from(d_bdly);
            input_sample_l =
                self.d_bc_l[(self.d_bc_xl - d_bdly).rem_euclid(DSC_BUF) as usize] * (1.0 - d_bi);
            d_bdly += 1;
            input_sample_l +=
                self.d_bc_l[(self.d_bc_xl - d_bdly).rem_euclid(DSC_BUF) as usize] * d_bi;
            self.d_bc_xl += 1;
            if self.d_bc_xl < 0 || self.d_bc_xl >= DSC_BUF {
                self.d_bc_xl = 0;
            }
            input_sample_l /= topd_b;
            input_sample_r *= topd_b;
            input_sample_r = input_sample_r.clamp(-0.222, 0.222);
            self.d_ba_r[self.d_ba_xr as usize] = input_sample_r;
            self.d_ba_pos_r *= 0.5;
            self.d_ba_pos_r += f64::abs(input_sample_r * (input_sample_r * 0.25 - 0.5) * 0.5);
            d_bdly = f64::floor(self.d_ba_pos_r * f64::from(DSC_BUF)) as i32;
            d_bi = self.d_ba_pos_r * f64::from(DSC_BUF) - f64::from(d_bdly);
            input_sample_r =
                self.d_ba_r[(self.d_ba_xr - d_bdly).rem_euclid(DSC_BUF) as usize] * (1.0 - d_bi);
            d_bdly += 1;
            input_sample_r +=
                self.d_ba_r[(self.d_ba_xr - d_bdly).rem_euclid(DSC_BUF) as usize] * d_bi;
            self.d_ba_xr += 1;
            if self.d_ba_xr < 0 || self.d_ba_xr >= DSC_BUF {
                self.d_ba_xr = 0;
            }
            self.d_bb_r[self.d_bb_xr as usize] = input_sample_r;
            self.d_bb_pos_r *= 0.5;
            self.d_bb_pos_r += f64::abs(input_sample_r * (input_sample_r * 0.25 - 0.5) * 0.5);
            d_bdly = f64::floor(self.d_bb_pos_r * f64::from(DSC_BUF)) as i32;
            d_bi = self.d_bb_pos_r * f64::from(DSC_BUF) - f64::from(d_bdly);
            input_sample_r =
                self.d_bb_r[(self.d_bb_xr - d_bdly).rem_euclid(DSC_BUF) as usize] * (1.0 - d_bi);
            d_bdly += 1;
            input_sample_r +=
                self.d_bb_r[(self.d_bb_xr - d_bdly).rem_euclid(DSC_BUF) as usize] * d_bi;
            self.d_bb_xr += 1;
            if self.d_bb_xr < 0 || self.d_bb_xr >= DSC_BUF {
                self.d_bb_xr = 0;
            }
            self.d_bc_r[self.d_bc_xr as usize] = input_sample_r;
            self.d_bc_pos_r *= 0.5;
            self.d_bc_pos_r += f64::abs(input_sample_r * (input_sample_r * 0.25 - 0.5) * 0.5);
            d_bdly = f64::floor(self.d_bc_pos_r * f64::from(DSC_BUF)) as i32;
            d_bi = self.d_bc_pos_r * f64::from(DSC_BUF) - f64::from(d_bdly);
            input_sample_r =
                self.d_bc_r[(self.d_bc_xr - d_bdly).rem_euclid(DSC_BUF) as usize] * (1.0 - d_bi);
            d_bdly += 1;
            input_sample_r +=
                self.d_bc_r[(self.d_bc_xr - d_bdly).rem_euclid(DSC_BUF) as usize] * d_bi;
            self.d_bc_xr += 1;
            if self.d_bc_xr < 0 || self.d_bc_xr >= DSC_BUF {
                self.d_bc_xr = 0;
            }
            input_sample_r /= topd_b;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
