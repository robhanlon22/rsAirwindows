//! PowerSag · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PowerSag",
    "rspsag",
    &[Parameter::new("Depth", 0.0), Parameter::new("Speed", 0.3)],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    d_l: Box<[f64]>,
    d_r: Box<[f64]>,
    control_l: f64,
    control_r: f64,
    gcount: i32,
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
            d_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_l), 0.0, 9000),
            d_r: crate::buffer(old.map(|s| &mut s.d_r), 0.0, 9000),
            control_l: 0.0,
            control_r: 0.0,
            gcount: 0,
        }
    }
}

impl Kernel<2> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_depth, control_speed] = params;
        let intensity = f64::powf(f64::from(control_depth), 5.0) * 80.0;
        let depth_a = f64::powf(f64::from(control_speed), 2.0);
        let offset_a: i32 = (depth_a * 3900.0) as i32 + 1;
        let mut clamp: f64;
        let mut thickness: f64;
        let mut out: f64;
        let mut bridgerectifier: f64;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            if self.gcount < 0 || self.gcount > 4000 {
                self.gcount = 4000;
            }
            self.d_l[(self.gcount + 4000) as usize] = {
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
            self.d_r[(self.gcount + 4000) as usize] = {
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
            self.gcount -= 1;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
