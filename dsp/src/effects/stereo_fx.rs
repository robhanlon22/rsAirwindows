//! StereoFX · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "StereoFX",
    "rsstfx",
    &[
        Parameter::new("Wide", 0.0),
        Parameter::new("MonoBs", 0.0),
        Parameter::new("CSquish", 0.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    iir_sample_a: f64,
    iir_sample_b: f64,
    noise: crate::noise::Stereo,
    flip: bool,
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
        let &[control_wide, control_mono_bs, control_c_squish] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut mid: f64;
        let mut side: f64;
        let stereowide = f64::from(control_wide);
        let centersquish = f64::from(control_c_squish);
        let density: f64 = stereowide * 2.4;
        let sustain: f64 = 1.0 - 1.0 / (1.0 + density / 7.0);
        let mut bridgerectifier: f64;
        let mut count: f64;
        let iir_amount = f64::powf(f64::from(control_mono_bs), 3.0) / overallscale;
        let tight: f64 = -0.33333333333333;
        let mut offset: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            mid = input_sample_l + input_sample_r;
            side = input_sample_l - input_sample_r;
            count = density;
            while count > 1.0 {
                bridgerectifier = f64::abs(side) * 1.57079633;
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                bridgerectifier = f64::sin(bridgerectifier);
                if side > 0.0 {
                    side = bridgerectifier;
                } else {
                    side = -bridgerectifier;
                }
                count -= 1.0;
            }
            bridgerectifier = f64::abs(side) * 1.57079633;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if side > 0.0 {
                side = side * (1.0 - count) + bridgerectifier * count;
            } else {
                side = side * (1.0 - count) - bridgerectifier * count;
            }
            bridgerectifier = f64::abs(side) * 1.57079633;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = (1.0 - f64::cos(bridgerectifier)) * std::f64::consts::PI;
            if side > 0.0 {
                side = side * (1.0 - sustain) + bridgerectifier * sustain;
            } else {
                side = side * (1.0 - sustain) - bridgerectifier * sustain;
            }
            offset = 0.666666666666666 + (1.0 - f64::abs(side)) * tight;
            offset = offset.clamp(0.0, 1.0);
            if self.flip {
                self.iir_sample_a =
                    self.iir_sample_a * (1.0 - offset * iir_amount) + side * (offset * iir_amount);
                side -= self.iir_sample_a;
            } else {
                self.iir_sample_b =
                    self.iir_sample_b * (1.0 - offset * iir_amount) + side * (offset * iir_amount);
                side -= self.iir_sample_b;
            }
            bridgerectifier = f64::abs(mid) / 1.273239544735162;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier) * 1.273239544735162;
            if mid > 0.0 {
                mid = mid * (1.0 - centersquish) + bridgerectifier * centersquish;
            } else {
                mid = mid * (1.0 - centersquish) - bridgerectifier * centersquish;
            }
            input_sample_l = (mid + side) / 2.0;
            input_sample_r = (mid - side) / 2.0;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
