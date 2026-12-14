//! Wider · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Wider",
    "rswidr",
    &[
        Parameter::new("Width", 0.5).linear(-1.0, 1.0),
        Parameter::new("Center", 0.5).linear(-1.0, 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    p: Box<[f64]>,
    count: i32,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(old: Option<&mut Self>) -> Self {
        Self {
            noise: crate::noise::Stereo::default(),
            p: crate::buffer(old.map(|s| &mut s.p), 0.0, 4099),
            count: 0,
        }
    }
}

impl Kernel<3> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_width, control_center, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut dry_sample_l: f64;
        let mut dry_sample_r: f64;
        let mut mid: f64;
        let mut side: f64;
        let mut out: f64;
        let densityside = f64::from(control_width) * 2.0 - 1.0;
        let densitymid = f64::from(control_center) * 2.0 - 1.0;
        let mut wet = f64::from(control_dry_wet);
        wet *= 0.5;
        let mut offset: f64 = (densityside - densitymid) / 2.0;
        if offset > 0.0 {
            offset = f64::sin(offset);
        }
        if offset < 0.0 {
            offset = -f64::sin(-offset);
        }
        offset = -(f64::powf(offset, 4.0) * 20.0 * overallscale);
        let near: i32 = f64::floor(f64::abs(offset)) as i32;
        let far_level = f64::abs(offset) - f64::from(near);
        let far: i32 = near + 1;
        let near_level: f64 = 1.0 - far_level;
        let mut bridgerectifier: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            dry_sample_l = input_sample_l;
            dry_sample_r = input_sample_r;
            mid = input_sample_l + input_sample_r;
            side = input_sample_l - input_sample_r;
            if densityside != 0.0 {
                out = f64::abs(densityside);
                bridgerectifier = f64::abs(side) * 1.57079633;
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                if densityside > 0.0 {
                    bridgerectifier = f64::sin(bridgerectifier);
                } else {
                    bridgerectifier = 1.0 - f64::cos(bridgerectifier);
                }
                if side > 0.0 {
                    side = side * (1.0 - out) + bridgerectifier * out;
                } else {
                    side = side * (1.0 - out) - bridgerectifier * out;
                }
            }
            if densitymid != 0.0 {
                out = f64::abs(densitymid);
                bridgerectifier = f64::abs(mid) * 1.57079633;
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                if densitymid > 0.0 {
                    bridgerectifier = f64::sin(bridgerectifier);
                } else {
                    bridgerectifier = 1.0 - f64::cos(bridgerectifier);
                }
                if mid > 0.0 {
                    mid = mid * (1.0 - out) + bridgerectifier * out;
                } else {
                    mid = mid * (1.0 - out) - bridgerectifier * out;
                }
            }
            if self.count < 1 || self.count > 2048 {
                self.count = 2048;
            }
            if offset > 0.0 {
                self.p[(self.count + 2048) as usize] = {
                    self.p[self.count as usize] = mid;
                    self.p[self.count as usize]
                };
                mid = self.p[(self.count + near) as usize] * near_level;
                mid += self.p[(self.count + far) as usize] * far_level;
            }
            if offset < 0.0 {
                self.p[(self.count + 2048) as usize] = {
                    self.p[self.count as usize] = side;
                    self.p[self.count as usize]
                };
                side = self.p[(self.count + near) as usize] * near_level;
                side += self.p[(self.count + far) as usize] * far_level;
            }
            self.count = i32::wrapping_sub(self.count, 1);
            input_sample_l = dry_sample_l * (1.0 - wet) + (mid + side) * wet;
            input_sample_r = dry_sample_r * (1.0 - wet) + (mid - side) * wet;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
