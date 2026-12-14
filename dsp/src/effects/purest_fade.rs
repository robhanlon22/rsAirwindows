//! PurestFade · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

const GAIN: Parameter = Parameter::new("Gain", 0.5).linear(-40.0, 40.0).unit("dB");

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("PurestFade", "rspurf", &[GAIN, Parameter::new("Fade", 1.0)]);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    gainchase: f64,
    settingchase: f64,
    gain_bchase: f64,
    chasespeed: f64,
}

impl Default for State {
    fn default() -> Self {
        Self {
            noise: crate::noise::Stereo::default(),
            gainchase: -90.0,
            settingchase: -90.0,
            gain_bchase: -90.0,
            chasespeed: 350.0,
        }
    }
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_gain, control_fade] = params;
        let inputgain = GAIN.plain(f64::from(control_gain));
        if self.settingchase != inputgain {
            self.chasespeed *= 2.0;
            self.settingchase = inputgain;
        }
        if self.chasespeed > 2500.0 {
            self.chasespeed = 2500.0;
        }
        if self.gainchase < -60.0 {
            self.gainchase = f64::powf(10.0, inputgain / 20.0);
        }
        let mut targetgain: f64;
        let target_bgain = f64::from(control_fade);
        if self.gain_bchase < 0.0 {
            self.gain_bchase = target_bgain;
        }
        let mut fade_speed: f64 = target_bgain;
        if fade_speed < 0.0027 {
            fade_speed = 0.0027;
        }
        fade_speed = sample_rate * 0.004 / fade_speed;
        let mut outputgain: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            targetgain = f64::powf(10.0, self.settingchase / 20.0);
            self.chasespeed *= 0.9999;
            self.chasespeed -= 0.01;
            if self.chasespeed < 350.0 {
                self.chasespeed = 350.0;
            }
            self.gainchase =
                (self.gainchase * self.chasespeed + targetgain) / (self.chasespeed + 1.0);
            self.gain_bchase = (self.gain_bchase * fade_speed + target_bgain) / (fade_speed + 1.0);
            outputgain = self.gainchase * self.gain_bchase;
            if outputgain != 1.0 {
                input_sample_l *= outputgain;
                input_sample_r *= outputgain;
                [*left_sample, *right_sample] = self
                    .noise
                    .output([input_sample_l, input_sample_r], precision);
            }
        }
    }
}
