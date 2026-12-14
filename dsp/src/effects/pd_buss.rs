//! PDBuss · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PDBuss",
    "rspdbu",
    &[Parameter::new("Gain", 1.0), Parameter::new("Drive", 1.0)],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    gainchase: f64,
    settingchase: f64,
    chasespeed: f64,
    previous_sample_l: f64,
    previous_sample_r: f64,
}

impl Default for State {
    fn default() -> Self {
        Self {
            noise: crate::noise::Stereo::default(),
            gainchase: -90.0,
            settingchase: -90.0,
            chasespeed: 350.0,
            previous_sample_l: 0.0,
            previous_sample_r: 0.0,
        }
    }
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_gain, control_drive] = params;
        let inputgain = f64::from(control_gain);
        let intensity = f64::from(control_drive);
        let mut apply_l: f64;
        let mut apply_r: f64;
        let mut dry_sample_l: f64;
        let mut dry_sample_r: f64;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        if self.settingchase != inputgain {
            self.chasespeed *= 2.0;
            self.settingchase = inputgain;
        }
        if self.chasespeed > 2500.0 {
            self.chasespeed = 2500.0;
        }
        if self.gainchase < 0.0 {
            self.gainchase = inputgain;
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            self.chasespeed *= 0.9999;
            self.chasespeed -= 0.01;
            if self.chasespeed < 350.0 {
                self.chasespeed = 350.0;
            }
            self.gainchase =
                (self.gainchase * self.chasespeed + inputgain) / (self.chasespeed + 1.0);
            if 1.0 != self.gainchase {
                input_sample_l *= self.gainchase;
                input_sample_r *= self.gainchase;
            }
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            input_sample_l = f64::asin(input_sample_l);
            input_sample_r = f64::asin(input_sample_r);
            dry_sample_l = input_sample_l;
            dry_sample_r = input_sample_r;
            input_sample_l = f64::sin(input_sample_l);
            input_sample_r = f64::sin(input_sample_r);
            apply_l = f64::abs(self.previous_sample_l + input_sample_l) / 2.0 * intensity;
            apply_r = f64::abs(self.previous_sample_r + input_sample_r) / 2.0 * intensity;
            input_sample_l = dry_sample_l * (1.0 - apply_l) + input_sample_l * apply_l;
            input_sample_r = dry_sample_r * (1.0 - apply_r) + input_sample_r * apply_r;
            self.previous_sample_l = f64::sin(dry_sample_l);
            self.previous_sample_r = f64::sin(dry_sample_r);
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
