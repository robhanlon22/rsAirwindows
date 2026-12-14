//! Pyewacket · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Pyewacket",
    "rspyew",
    &[
        Parameter::new("Input Gain", 0.5)
            .linear(-12.0, 12.0)
            .unit("dB"),
        Parameter::new("Release", 0.5),
        Parameter::new("Output Gain", 0.5)
            .linear(-12.0, 12.0)
            .unit("dB"),
    ],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    chase: f64,
    lastrectifier_l: f64,
    lastrectifier_r: f64,
}

impl Default for State {
    fn default() -> Self {
        Self {
            noise: crate::noise::Stereo::default(),
            chase: 1.0,
            lastrectifier_l: 0.0,
            lastrectifier_r: 0.0,
        }
    }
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
        let &[control_input_gain, control_release, control_output_gain] = params;
        let overallscale = crate::math::scale(sample_rate);
        let fp_old: f64 = 0.6180339887498949;
        let fp_new: f64 = 1.0 - fp_old;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut bridgerectifier: f64;
        let mut temprectifier: f64;
        let mut input_sense: f64;
        let input_gain = f64::powf(10.0, (f64::from(control_input_gain) * 24.0 - 12.0) / 20.0);
        let attack = (f64::from(control_release) + 0.5) * 0.006 / overallscale;
        let decay = (f64::from(control_release) + 0.01) * 0.0004 / overallscale;
        let output_gain = f64::powf(10.0, (f64::from(control_output_gain) * 24.0 - 12.0) / 20.0);
        let mut wet: f64;
        let mut maxblur: f64;
        let mut blurdry: f64;
        let mut out: f64;
        let mut dry: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            if input_gain != 1.0 {
                input_sample_l *= input_gain;
                input_sample_r *= input_gain;
            }
            input_sense = f64::abs(input_sample_l);
            if f64::abs(input_sample_r) > input_sense {
                input_sense = f64::abs(input_sample_r);
            }
            if self.chase < input_sense {
                self.chase += attack;
            }
            if self.chase > 1.0 {
                self.chase = 1.0;
            }
            if self.chase > input_sense {
                self.chase -= decay;
            }
            if self.chase < 0.0 {
                self.chase = 0.0;
            }
            out = {
                wet = self.chase;
                wet
            };
            if wet > 1.0 {
                wet = 1.0;
            }
            maxblur = wet * fp_new;
            blurdry = 1.0 - maxblur;
            if out > fp_old {
                out = fp_old - (out - fp_old);
            }
            if out < 0.0 {
                out = 0.0;
            }
            dry = 1.0 - wet;
            input_sample_l = input_sample_l.clamp(-1.57079633, 1.57079633);
            input_sample_r = input_sample_r.clamp(-1.57079633, 1.57079633);
            bridgerectifier = f64::abs(input_sample_l);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            temprectifier = 1.0 - f64::cos(bridgerectifier);
            bridgerectifier = self.lastrectifier_l * maxblur + temprectifier * blurdry;
            self.lastrectifier_l = temprectifier;
            if input_sample_l > 0.0 {
                input_sample_l = input_sample_l * dry + bridgerectifier * out;
            } else {
                input_sample_l = input_sample_l * dry - bridgerectifier * out;
            }
            bridgerectifier = f64::abs(input_sample_r);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            temprectifier = 1.0 - f64::cos(bridgerectifier);
            bridgerectifier = self.lastrectifier_r * maxblur + temprectifier * blurdry;
            self.lastrectifier_r = temprectifier;
            if input_sample_r > 0.0 {
                input_sample_r = input_sample_r * dry + bridgerectifier * out;
            } else {
                input_sample_r = input_sample_r * dry - bridgerectifier * out;
            }
            if output_gain != 1.0 {
                input_sample_l *= output_gain;
                input_sample_r *= output_gain;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
