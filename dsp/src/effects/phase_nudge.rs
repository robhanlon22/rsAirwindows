//! PhaseNudge · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PhaseNudge",
    "rspsng",
    &[
        Parameter::new("Phase Nudge", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    d_l: Box<[f64]>,
    d_r: Box<[f64]>,
    one: i32,
    maxdelay: i32,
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
            d_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_l), 0.0, 1503),
            d_r: crate::buffer(old.map(|s| &mut s.d_r), 0.0, 1503),
            one: 1,
            maxdelay: 9001,
            noise: crate::noise::Stereo::default(),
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
        let &[control_phase_nudge, control_dry_wet] = params;
        let mut allpasstemp: i32;
        let outallpass: f64 = 0.6180339887498949;
        let maxdelay_target: i32 = (f64::powf(f64::from(control_phase_nudge), 3.0) * 1501.0) as i32;
        let wet = f64::from(control_dry_wet);
        let mut bridgerectifier: f64;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut dry_sample_l: f64;
        let mut dry_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            dry_sample_l = input_sample_l;
            dry_sample_r = input_sample_r;
            input_sample_l /= 4.0;
            input_sample_r /= 4.0;
            bridgerectifier = f64::abs(input_sample_l);
            bridgerectifier = f64::sin(bridgerectifier);
            if input_sample_l > 0.0 {
                input_sample_l = bridgerectifier;
            } else {
                input_sample_l = -bridgerectifier;
            }
            bridgerectifier = f64::abs(input_sample_r);
            bridgerectifier = f64::sin(bridgerectifier);
            if input_sample_r > 0.0 {
                input_sample_r = bridgerectifier;
            } else {
                input_sample_r = -bridgerectifier;
            }
            if f64::abs(f64::from(self.maxdelay - maxdelay_target)) > 1500.0 {
                self.maxdelay = maxdelay_target;
            }
            if self.maxdelay < maxdelay_target {
                self.maxdelay += 1;
                self.d_l[self.maxdelay as usize] =
                    (self.d_l[0] + self.d_l[(self.maxdelay - 1) as usize]) / 2.0;
                self.d_r[self.maxdelay as usize] =
                    (self.d_r[0] + self.d_r[(self.maxdelay - 1) as usize]) / 2.0;
            }
            if self.maxdelay > maxdelay_target {
                self.maxdelay -= 1;
                self.d_l[self.maxdelay as usize] =
                    (self.d_l[0] + self.d_l[self.maxdelay as usize]) / 2.0;
                self.d_r[self.maxdelay as usize] =
                    (self.d_r[0] + self.d_r[self.maxdelay as usize]) / 2.0;
            }
            allpasstemp = self.one - 1;
            if allpasstemp < 0 || allpasstemp > self.maxdelay {
                allpasstemp = self.maxdelay;
            }
            input_sample_l -= self.d_l[allpasstemp as usize] * outallpass;
            input_sample_r -= self.d_r[allpasstemp as usize] * outallpass;
            self.d_l[self.one as usize] = input_sample_l;
            self.d_r[self.one as usize] = input_sample_r;
            input_sample_l *= outallpass;
            input_sample_r *= outallpass;
            self.one -= 1;
            if self.one < 0 || self.one > self.maxdelay {
                self.one = self.maxdelay;
            }
            input_sample_l += self.d_l[self.one as usize];
            input_sample_r += self.d_r[self.one as usize];
            bridgerectifier = f64::abs(input_sample_l);
            bridgerectifier = 1.0 - f64::cos(bridgerectifier);
            if input_sample_l > 0.0 {
                input_sample_l -= bridgerectifier;
            } else {
                input_sample_l += bridgerectifier;
            }
            bridgerectifier = f64::abs(input_sample_r);
            bridgerectifier = 1.0 - f64::cos(bridgerectifier);
            if input_sample_r > 0.0 {
                input_sample_r -= bridgerectifier;
            } else {
                input_sample_r += bridgerectifier;
            }
            input_sample_l *= 4.0;
            input_sample_r *= 4.0;
            if wet < 1.0 {
                input_sample_l = dry_sample_l * (1.0 - wet) + input_sample_l * wet;
                input_sample_r = dry_sample_r * (1.0 - wet) + input_sample_r * wet;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
