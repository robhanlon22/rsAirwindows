//! Console4Channel · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Console4Channel", "rsconh", &[Parameter::new("Trim", 1.0)]);

#[derive(Debug)]
struct State {
    gainchase: f64,
    settingchase: f64,
    chasespeed: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            gainchase: -90.0,
            settingchase: -90.0,
            chasespeed: 350.0,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_trim] = params;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut half: f64;
        let mut falf: f64;
        if self.settingchase != f64::from(control_trim) {
            self.chasespeed *= 2.0;
            self.settingchase = f64::from(control_trim);
        }
        if self.chasespeed > 2500.0 {
            self.chasespeed = 2500.0;
        }
        if self.gainchase < 0.0 {
            self.gainchase = f64::from(control_trim);
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            self.chasespeed *= 0.9999;
            self.chasespeed -= 0.01;
            if self.chasespeed < 350.0 {
                self.chasespeed = 350.0;
            }
            self.gainchase = (self.gainchase * self.chasespeed + f64::from(control_trim))
                / (self.chasespeed + 1.0);
            if 1.0 != self.gainchase {
                input_sample_l *= self.gainchase;
                input_sample_r *= self.gainchase;
            }
            half = input_sample_l;
            falf = f64::abs(half);
            half *= falf;
            half *= falf;
            input_sample_l -= half;
            half = input_sample_r;
            falf = f64::abs(half);
            half *= falf;
            half *= falf;
            input_sample_r -= half;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
