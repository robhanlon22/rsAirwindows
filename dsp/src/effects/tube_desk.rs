//! TubeDesk · Airwindows (MIT)
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>("TubeDesk", "rstdsk", &[]);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    gcount: i32,
    d_l: Box<[f64]>,
    control_l: f64,
    last_sample_l: f64,
    last_out_sample_l: f64,
    last_slew_l: f64,
    d_r: Box<[f64]>,
    control_r: f64,
    last_sample_r: f64,
    last_out_sample_r: f64,
    last_slew_r: f64,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        Self {
            noise: crate::noise::Stereo::default(),
            gcount: 0,
            d_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_l), 0.0, 5000),
            control_l: 0.0,
            last_sample_l: 0.0,
            last_out_sample_l: 0.0,
            last_slew_l: 0.0,
            d_r: crate::buffer(old.map(|s| &mut s.d_r), 0.0, 5000),
            control_r: 0.0,
            last_sample_r: 0.0,
            last_out_sample_r: 0.0,
            last_slew_r: 0.0,
        }
    }
}

impl Kernel<0> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let overallscale = crate::math::scale(sample_rate);
        let intensity: f64 = 0.4384938;
        let depth_a: f64 = 549.0;
        let mut offset_a: i32 = (depth_a * overallscale) as i32;
        offset_a = offset_a.clamp(1, 2440);
        let mut clamp: f64;
        let mut thickness: f64;
        let mut out: f64;
        let gain: f64 = 0.5;
        let mut slewgain: f64 = 0.128;
        let mut prevslew: f64 = 0.105;
        let mut balance_b: f64 = 0.0001;
        slewgain *= overallscale;
        prevslew *= overallscale;
        balance_b /= overallscale;
        let balance_a: f64 = 1.0 - balance_b;
        let mut slew: f64;
        let mut bridgerectifier: f64;
        let mut comb_sample: f64;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut dry_sample_l: f64;
        let mut dry_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            dry_sample_l = input_sample_l;
            dry_sample_r = input_sample_r;
            if self.gcount < 0 || self.gcount > 2450 {
                self.gcount = 2450;
            }
            self.d_l[(self.gcount + 2450) as usize] = {
                self.d_l[self.gcount as usize] = f64::abs(input_sample_l) * intensity;
                self.d_l[self.gcount as usize]
            };
            self.control_l += self.d_l[self.gcount as usize] / f64::from(offset_a);
            self.control_l -= self.d_l[(self.gcount + offset_a) as usize] / f64::from(offset_a);
            self.control_l -= 1e-06;
            clamp = 1.0;
            if self.control_l < 0.0 {
                self.control_l = 0.0;
            }
            if self.control_l > 1.0 {
                clamp -= self.control_l - 1.0;
                self.control_l = 1.0;
            }
            if clamp < 0.5 {
                clamp = 0.5;
            }
            thickness = (1.0 - self.control_l) * 2.0 - 1.0;
            out = f64::abs(thickness);
            bridgerectifier = f64::abs(input_sample_l);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            if thickness > 0.0 {
                bridgerectifier = f64::sin(bridgerectifier);
            } else {
                bridgerectifier = 1.0 - f64::cos(bridgerectifier);
            }
            if input_sample_l > 0.0 {
                input_sample_l = input_sample_l * (1.0 - out) + bridgerectifier * out;
            } else {
                input_sample_l = input_sample_l * (1.0 - out) - bridgerectifier * out;
            }
            input_sample_l *= clamp;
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
            comb_sample = f64::abs(dry_sample_l * self.last_sample_l);
            if comb_sample > 1.0 {
                comb_sample = 1.0;
            }
            input_sample_l -= self.last_slew_l * comb_sample * prevslew;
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
            self.d_r[(self.gcount + 2450) as usize] = {
                self.d_r[self.gcount as usize] = f64::abs(input_sample_r) * intensity;
                self.d_r[self.gcount as usize]
            };
            self.control_r += self.d_r[self.gcount as usize] / f64::from(offset_a);
            self.control_r -= self.d_r[(self.gcount + offset_a) as usize] / f64::from(offset_a);
            self.control_r -= 1e-06;
            clamp = 1.0;
            if self.control_r < 0.0 {
                self.control_r = 0.0;
            }
            if self.control_r > 1.0 {
                clamp -= self.control_r - 1.0;
                self.control_r = 1.0;
            }
            if clamp < 0.5 {
                clamp = 0.5;
            }
            thickness = (1.0 - self.control_r) * 2.0 - 1.0;
            out = f64::abs(thickness);
            bridgerectifier = f64::abs(input_sample_r);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            if thickness > 0.0 {
                bridgerectifier = f64::sin(bridgerectifier);
            } else {
                bridgerectifier = 1.0 - f64::cos(bridgerectifier);
            }
            if input_sample_r > 0.0 {
                input_sample_r = input_sample_r * (1.0 - out) + bridgerectifier * out;
            } else {
                input_sample_r = input_sample_r * (1.0 - out) - bridgerectifier * out;
            }
            input_sample_r *= clamp;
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
            comb_sample = f64::abs(dry_sample_r * self.last_sample_r);
            if comb_sample > 1.0 {
                comb_sample = 1.0;
            }
            input_sample_r -= self.last_slew_r * comb_sample * prevslew;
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
            self.gcount -= 1;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
