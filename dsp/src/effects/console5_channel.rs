//! Console5Channel · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Console5Channel", "rsconj", &[Parameter::new("Input", 1.0)]);

#[derive(Debug)]
struct State {
    last_sample_channel_l: f64,
    last_sample_channel_r: f64,
    last_fx_channel_l: f64,
    last_fx_channel_r: f64,
    iir_correct_l: f64,
    iir_correct_r: f64,
    gainchase: f64,
    settingchase: f64,
    chasespeed: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            last_sample_channel_l: 0.0,
            last_sample_channel_r: 0.0,
            last_fx_channel_l: 0.0,
            last_fx_channel_r: 0.0,
            iir_correct_l: 0.0,
            iir_correct_r: 0.0,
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
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_input] = params;
        let overallscale = crate::math::scale(sample_rate);
        let inputgain = f64::from(control_input);
        let mut difference_l: f64;
        let mut difference_r: f64;
        let mut near_zero_l: f64;
        let mut near_zero_r: f64;
        let servo_trim: f64 = 1e-07 / overallscale;
        let bass_trim: f64 = 0.005 / overallscale;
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
            difference_l = self.last_sample_channel_l - input_sample_l;
            self.last_sample_channel_l = input_sample_l;
            difference_r = self.last_sample_channel_r - input_sample_r;
            self.last_sample_channel_r = input_sample_r;
            difference_l = difference_l.clamp(-1.0, 1.0);
            difference_r = difference_r.clamp(-1.0, 1.0);
            difference_l = self.last_fx_channel_l + f64::asin(difference_l);
            difference_r = self.last_fx_channel_r + f64::asin(difference_r);
            self.iir_correct_l += input_sample_l - difference_l;
            input_sample_l = difference_l;
            self.iir_correct_r += input_sample_r - difference_r;
            input_sample_r = difference_r;
            self.last_fx_channel_l = input_sample_l;
            self.last_fx_channel_r = input_sample_r;
            self.last_fx_channel_l = self.last_fx_channel_l.clamp(-1.0, 1.0);
            self.last_fx_channel_r = self.last_fx_channel_r.clamp(-1.0, 1.0);
            near_zero_l = f64::powf(f64::abs(f64::abs(self.last_fx_channel_l) - 1.0), 2.0);
            near_zero_r = f64::powf(f64::abs(f64::abs(self.last_fx_channel_r) - 1.0), 2.0);
            if self.iir_correct_l > 0.0 {
                self.iir_correct_l -= servo_trim;
            }
            if self.iir_correct_l < 0.0 {
                self.iir_correct_l += servo_trim;
            }
            if self.iir_correct_r > 0.0 {
                self.iir_correct_r -= servo_trim;
            }
            if self.iir_correct_r < 0.0 {
                self.iir_correct_r += servo_trim;
            }
            self.last_fx_channel_l += self.iir_correct_l * 5e-07;
            self.last_fx_channel_r += self.iir_correct_r * 5e-07;
            self.last_fx_channel_l *= 1.0 - near_zero_l * bass_trim;
            self.last_fx_channel_r *= 1.0 - near_zero_r * bass_trim;
            input_sample_l = input_sample_l.clamp(-1.57079633, 1.57079633);
            input_sample_l = f64::sin(input_sample_l);
            input_sample_r = input_sample_r.clamp(-1.57079633, 1.57079633);
            input_sample_r = f64::sin(input_sample_r);
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
