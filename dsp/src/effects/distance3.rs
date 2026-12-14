//! Distance3 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Distance3",
    "rsdisv",
    &[
        Parameter::new("Distance", 0.5)
            .linear(0.0, 10.0)
            .unit("miles"),
        Parameter::new("Top dB", 0.5).linear(70.0, 140.0).unit("dB"),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

const DSC_BUF: i32 = 90;
#[derive(Debug)]
struct State {
    lastclamp_al: f64,
    clamp_al: f64,
    change_al: f64,
    prevresult_al: f64,
    last_al: f64,
    lastclamp_bl: f64,
    clamp_bl: f64,
    change_bl: f64,
    prevresult_bl: f64,
    last_bl: f64,
    lastclamp_cl: f64,
    clamp_cl: f64,
    change_cl: f64,
    prevresult_cl: f64,
    last_cl: f64,
    d_ba_l: [f64; 95],
    d_ba_pos_l: f64,
    d_ba_xl: i32,
    d_bb_l: [f64; 95],
    d_bb_pos_l: f64,
    d_bb_xl: i32,
    d_bc_l: [f64; 95],
    d_bc_pos_l: f64,
    d_bc_xl: i32,
    lastclamp_ar: f64,
    clamp_ar: f64,
    change_ar: f64,
    prevresult_ar: f64,
    last_ar: f64,
    lastclamp_br: f64,
    clamp_br: f64,
    change_br: f64,
    prevresult_br: f64,
    last_br: f64,
    lastclamp_cr: f64,
    clamp_cr: f64,
    change_cr: f64,
    prevresult_cr: f64,
    last_cr: f64,
    d_ba_r: [f64; 95],
    d_ba_pos_r: f64,
    d_ba_xr: i32,
    d_bb_r: [f64; 95],
    d_bb_pos_r: f64,
    d_bb_xr: i32,
    d_bc_r: [f64; 95],
    d_bc_pos_r: f64,
    d_bc_xr: i32,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            lastclamp_al: 0.0,
            clamp_al: 0.0,
            change_al: 0.0,
            prevresult_al: 0.0,
            last_al: 0.0,
            lastclamp_bl: 0.0,
            clamp_bl: 0.0,
            change_bl: 0.0,
            prevresult_bl: 0.0,
            last_bl: 0.0,
            lastclamp_cl: 0.0,
            clamp_cl: 0.0,
            change_cl: 0.0,
            prevresult_cl: 0.0,
            last_cl: 0.0,
            d_ba_l: [0.0; 95],
            d_ba_pos_l: 0.0,
            d_ba_xl: 1,
            d_bb_l: [0.0; 95],
            d_bb_pos_l: 0.0,
            d_bb_xl: 1,
            d_bc_l: [0.0; 95],
            d_bc_pos_l: 0.0,
            d_bc_xl: 1,
            lastclamp_ar: 0.0,
            clamp_ar: 0.0,
            change_ar: 0.0,
            prevresult_ar: 0.0,
            last_ar: 0.0,
            lastclamp_br: 0.0,
            clamp_br: 0.0,
            change_br: 0.0,
            prevresult_br: 0.0,
            last_br: 0.0,
            lastclamp_cr: 0.0,
            clamp_cr: 0.0,
            change_cr: 0.0,
            prevresult_cr: 0.0,
            last_cr: 0.0,
            d_ba_r: [0.0; 95],
            d_ba_pos_r: 0.0,
            d_ba_xr: 1,
            d_bb_r: [0.0; 95],
            d_bb_pos_r: 0.0,
            d_bb_xr: 1,
            d_bc_r: [0.0; 95],
            d_bc_pos_r: 0.0,
            d_bc_xr: 1,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_distance, control_top_d_b, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut softslew = f64::from(control_distance) * 100.0 + 0.5;
        softslew *= overallscale;
        let outslew: f64 = softslew * (1.0 - f64::from(control_distance) * 0.333);
        let refd_b = f64::from(control_top_d_b) * 70.0 + 70.0;
        let topd_b: f64 = 7.5e-08 * f64::powf(10.0, refd_b / 20.0) * overallscale;
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            input_sample_l *= softslew;
            self.lastclamp_al = self.clamp_al;
            self.clamp_al = input_sample_l - self.last_al;
            let mut postfilter: f64 = {
                self.change_al = f64::abs(self.clamp_al - self.lastclamp_al);
                self.change_al
            };
            postfilter += softslew / 2.0;
            input_sample_l /= outslew;
            input_sample_l += self.prevresult_al * postfilter;
            input_sample_l /= postfilter + 1.0;
            self.prevresult_al = input_sample_l;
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
            input_sample_l /= topd_b;
            input_sample_l *= softslew;
            self.lastclamp_bl = self.clamp_bl;
            self.clamp_bl = input_sample_l - self.last_bl;
            self.change_bl = f64::abs(self.clamp_bl - self.lastclamp_bl);
            postfilter = self.change_bl;
            postfilter += softslew / 2.0;
            self.last_bl = input_sample_l;
            input_sample_l /= outslew;
            input_sample_l += self.prevresult_bl * postfilter;
            input_sample_l /= postfilter + 1.0;
            self.prevresult_bl = input_sample_l;
            input_sample_l *= topd_b;
            input_sample_l = input_sample_l.clamp(-0.222, 0.222);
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
            input_sample_l /= topd_b;
            input_sample_l *= softslew;
            self.lastclamp_cl = self.clamp_cl;
            self.clamp_cl = input_sample_l - self.last_cl;
            self.change_cl = f64::abs(self.clamp_cl - self.lastclamp_cl);
            postfilter = self.change_cl;
            postfilter += softslew / 2.0;
            self.last_cl = input_sample_l;
            input_sample_l /= softslew;
            input_sample_l += self.prevresult_cl * postfilter;
            input_sample_l /= postfilter + 1.0;
            self.prevresult_cl = input_sample_l;
            input_sample_l *= topd_b;
            input_sample_l = input_sample_l.clamp(-0.222, 0.222);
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
            if wet < 1.0 {
                input_sample_l = dry_sample_l * (1.0 - wet) + input_sample_l * wet;
            }
            input_sample_r *= softslew;
            self.lastclamp_ar = self.clamp_ar;
            self.clamp_ar = input_sample_r - self.last_ar;
            self.change_ar = f64::abs(self.clamp_ar - self.lastclamp_ar);
            postfilter = self.change_ar;
            postfilter += softslew / 2.0;
            input_sample_r /= outslew;
            input_sample_r += self.prevresult_ar * postfilter;
            input_sample_r /= postfilter + 1.0;
            self.prevresult_ar = input_sample_r;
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
            input_sample_r /= topd_b;
            input_sample_r *= softslew;
            self.lastclamp_br = self.clamp_br;
            self.clamp_br = input_sample_r - self.last_br;
            self.change_br = f64::abs(self.clamp_br - self.lastclamp_br);
            postfilter = self.change_br;
            postfilter += softslew / 2.0;
            self.last_br = input_sample_r;
            input_sample_r /= outslew;
            input_sample_r += self.prevresult_br * postfilter;
            input_sample_r /= postfilter + 1.0;
            self.prevresult_br = input_sample_r;
            input_sample_r *= topd_b;
            input_sample_r = input_sample_r.clamp(-0.222, 0.222);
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
            input_sample_r /= topd_b;
            input_sample_r *= softslew;
            self.lastclamp_cr = self.clamp_cr;
            self.clamp_cr = input_sample_r - self.last_cr;
            self.change_cr = f64::abs(self.clamp_cr - self.lastclamp_cr);
            postfilter = self.change_cr;
            postfilter += softslew / 2.0;
            self.last_cr = input_sample_r;
            input_sample_r /= softslew;
            input_sample_r += self.prevresult_cr * postfilter;
            input_sample_r /= postfilter + 1.0;
            self.prevresult_cr = input_sample_r;
            input_sample_r *= topd_b;
            input_sample_r = input_sample_r.clamp(-0.222, 0.222);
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
            if wet < 1.0 {
                input_sample_r = dry_sample_r * (1.0 - wet) + input_sample_r * wet;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
