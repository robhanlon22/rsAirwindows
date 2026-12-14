//! FastDistance2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("FastDistance2", "rsfds2", &[Parameter::new("Distnce", 0.0)]);

#[derive(Debug, Default)]
struct State {
    fdl_a: f32,
    fdl_b: f32,
    fdl_c: f32,
    fdl_d: f32,
    fdl_e: f32,
    fdl_f: f32,
    fdl_g: f32,
    fdl_h: f32,
    fdr_a: f32,
    fdr_b: f32,
    fdr_c: f32,
    fdr_d: f32,
    fdr_e: f32,
    fdr_f: f32,
    fdr_g: f32,
    fdr_h: f32,
    noise: crate::noise::Stereo,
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
        if precision.is_single() {
            return self.render_single(sample_rate, params, left, right);
        }
        let control_distnce = params[0];
        let overallscale = crate::math::scale(sample_rate);
        let distance: f32 = f64::powf(
            f64::from(1.0f32 - control_distnce),
            overallscale + f64::from(1.0f32),
        ) as f32;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            input_sample_l *= f64::from(0.5f32);
            input_sample_r *= f64::from(0.5f32);
            self.fdl_e = (f64::from(distance * 0.875f32)
                * (input_sample_l - f64::from(self.fdl_a) - f64::from(self.fdl_e))
                + f64::from(self.fdl_e)) as f32;
            self.fdl_f = distance * (self.fdl_a - self.fdl_b - self.fdl_f) + self.fdl_f;
            self.fdl_g = distance * (self.fdl_b - self.fdl_c - self.fdl_g) + self.fdl_g;
            self.fdl_h = distance * (self.fdl_c - self.fdl_d - self.fdl_h) + self.fdl_h;
            self.fdl_a += distance * 0.875f32 * self.fdl_e;
            self.fdl_b += distance * self.fdl_f;
            self.fdl_c += distance * self.fdl_g;
            self.fdl_d += distance * self.fdl_h;
            input_sample_l = f64::from(self.fdl_c + self.fdl_d);
            self.fdr_e = (f64::from(distance * 0.875f32)
                * (input_sample_r - f64::from(self.fdr_a) - f64::from(self.fdr_e))
                + f64::from(self.fdr_e)) as f32;
            self.fdr_f = distance * (self.fdr_a - self.fdr_b - self.fdr_f) + self.fdr_f;
            self.fdr_g = distance * (self.fdr_b - self.fdr_c - self.fdr_g) + self.fdr_g;
            self.fdr_h = distance * (self.fdr_c - self.fdr_d - self.fdr_h) + self.fdr_h;
            self.fdr_a += distance * 0.875f32 * self.fdr_e;
            self.fdr_b += distance * self.fdr_f;
            self.fdr_c += distance * self.fdr_g;
            self.fdr_d += distance * self.fdr_h;
            input_sample_r = f64::from(self.fdr_c + self.fdr_d);
            crate::noise::xorshift(&mut self.noise.left);
            crate::noise::xorshift(&mut self.noise.right);
            crate::noise::decorrelate(self.noise.left, &mut self.noise.right);
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
// This processor has distinct arithmetic in the original float path.
impl State {
    fn render_single(
        &mut self,
        sample_rate: f64,
        params: &[f32],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let control_distnce = params[0];
        let overallscale = crate::math::scale(sample_rate);
        let distance: f32 = f64::powf(
            f64::from(1.0f32 - control_distnce),
            overallscale + f64::from(1.0f32),
        ) as f32;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let mut input_sample_l: f32 = *left_sample as f32;
            let mut input_sample_r: f32 = *right_sample as f32;
            if f64::abs(f64::from(input_sample_l)) < 1.18e-23 {
                input_sample_l = (f64::from(self.noise.left) * 1.18e-17) as f32;
            }
            if f64::abs(f64::from(input_sample_r)) < 1.18e-23 {
                input_sample_r = (f64::from(self.noise.right) * 1.18e-17) as f32;
            }
            input_sample_l *= 0.5f32;
            input_sample_r *= 0.5f32;
            self.fdl_e =
                distance * 0.875f32 * (input_sample_l - self.fdl_a - self.fdl_e) + self.fdl_e;
            self.fdl_f = distance * (self.fdl_a - self.fdl_b - self.fdl_f) + self.fdl_f;
            self.fdl_g = distance * (self.fdl_b - self.fdl_c - self.fdl_g) + self.fdl_g;
            self.fdl_h = distance * (self.fdl_c - self.fdl_d - self.fdl_h) + self.fdl_h;
            self.fdl_a += distance * 0.875f32 * self.fdl_e;
            self.fdl_b += distance * self.fdl_f;
            self.fdl_c += distance * self.fdl_g;
            self.fdl_d += distance * self.fdl_h;
            input_sample_l = self.fdl_c + self.fdl_d;
            self.fdr_e =
                distance * 0.875f32 * (input_sample_r - self.fdr_a - self.fdr_e) + self.fdr_e;
            self.fdr_f = distance * (self.fdr_a - self.fdr_b - self.fdr_f) + self.fdr_f;
            self.fdr_g = distance * (self.fdr_b - self.fdr_c - self.fdr_g) + self.fdr_g;
            self.fdr_h = distance * (self.fdr_c - self.fdr_d - self.fdr_h) + self.fdr_h;
            self.fdr_a += distance * 0.875f32 * self.fdr_e;
            self.fdr_b += distance * self.fdr_f;
            self.fdr_c += distance * self.fdr_g;
            self.fdr_d += distance * self.fdr_h;
            input_sample_r = self.fdr_c + self.fdr_d;
            let mut expon: i32;
            expon = crate::noise::exponent(f64::from(input_sample_l));
            crate::noise::xorshift(&mut self.noise.left);
            input_sample_l = (f64::from(input_sample_l)
                + ((f64::from(self.noise.left) - 2147483647.0)
                    * 3.553e-44
                    * f64::powf(2.0, f64::from(expon + 62)))) as f32;
            expon = crate::noise::exponent(f64::from(input_sample_r));
            crate::noise::xorshift(&mut self.noise.right);
            crate::noise::decorrelate(self.noise.left, &mut self.noise.right);
            input_sample_r = (f64::from(input_sample_r)
                + ((f64::from(self.noise.right) - 2147483647.0)
                    * 3.553e-44
                    * f64::powf(2.0, f64::from(expon + 62)))) as f32;
            *left_sample = f64::from(input_sample_l);
            *right_sample = f64::from(input_sample_r);
        }
    }
}
