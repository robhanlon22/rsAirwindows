//! Desk · Airwindows (MIT)
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>("Desk", "rsdesk", &[]);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
    last_sample_l: f64,
    last_out_sample_l: f64,
    last_slew_l: f64,
    last_sample_r: f64,
    last_out_sample_r: f64,
    last_slew_r: f64,
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let gain: f64 = 0.135;
        let mut slewgain: f64 = 0.208;
        let mut prevslew: f64 = 0.333;
        let mut balance_b: f64 = 0.0001;
        let overallscale = crate::math::scale(sample_rate);
        slewgain *= overallscale;
        prevslew *= overallscale;
        balance_b /= overallscale;
        let balance_a: f64 = 1.0 - balance_b;
        let mut slew: f64;
        let mut bridgerectifier: f64;
        let mut combsample: f64;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut dry_sample_l: f64;
        let mut dry_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            dry_sample_l = input_sample_l;
            dry_sample_r = input_sample_r;
            slew = input_sample_l - self.last_sample_l;
            self.last_sample_l = input_sample_l;
            bridgerectifier = f64::abs(slew * slewgain);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.0;
            } else {
                bridgerectifier = f64::sin(bridgerectifier);
            }
            if slew > 0.0 {
                slew = bridgerectifier / slewgain;
            } else {
                slew = -(bridgerectifier / slewgain);
            }
            input_sample_l =
                self.last_out_sample_l * balance_a + self.last_sample_l * balance_b + slew;
            self.last_out_sample_l = input_sample_l;
            combsample = f64::abs(dry_sample_l * self.last_sample_l);
            if combsample > 1.0 {
                combsample = 1.0;
            }
            input_sample_l -= self.last_slew_l * combsample * prevslew;
            self.last_slew_l = slew;
            input_sample_l *= gain;
            bridgerectifier = f64::abs(input_sample_l);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.0;
            } else {
                bridgerectifier = f64::sin(bridgerectifier);
            }
            if input_sample_l > 0.0 {
                input_sample_l = bridgerectifier;
            } else {
                input_sample_l = -bridgerectifier;
            }
            input_sample_l /= gain;
            slew = input_sample_r - self.last_sample_r;
            self.last_sample_r = input_sample_r;
            bridgerectifier = f64::abs(slew * slewgain);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.0;
            } else {
                bridgerectifier = f64::sin(bridgerectifier);
            }
            if slew > 0.0 {
                slew = bridgerectifier / slewgain;
            } else {
                slew = -(bridgerectifier / slewgain);
            }
            input_sample_r =
                self.last_out_sample_r * balance_a + self.last_sample_r * balance_b + slew;
            self.last_out_sample_r = input_sample_r;
            combsample = f64::abs(dry_sample_r * self.last_sample_r);
            if combsample > 1.0 {
                combsample = 1.0;
            }
            input_sample_r -= self.last_slew_r * combsample * prevslew;
            self.last_slew_r = slew;
            input_sample_r *= gain;
            bridgerectifier = f64::abs(input_sample_r);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.0;
            } else {
                bridgerectifier = f64::sin(bridgerectifier);
            }
            if input_sample_r > 0.0 {
                input_sample_r = bridgerectifier;
            } else {
                input_sample_r = -bridgerectifier;
            }
            input_sample_r /= gain;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
