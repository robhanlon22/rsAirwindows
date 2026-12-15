//! Smooth the dB setting separately from the linear fade. Unity gain
//! leaves both samples and noise seeds untouched.
use crate::{Precision, noise};

#[derive(Debug)]
pub struct Gain {
    decibels: f64,
    gain: f64,
    fade: f64,
    speed: f64,
    noise: noise::Stereo,
}

impl Default for Gain {
    fn default() -> Self {
        Self {
            decibels: -90.0,
            gain: -90.0,
            fade: -90.0,
            speed: 350.0,
            noise: Default::default(),
        }
    }
}

impl Gain {
    fn set_target(&mut self, db: f64, fade: f64) -> f64 {
        if self.decibels != db {
            self.speed = (self.speed * 2.0).min(2500.0);
            self.decibels = db;
        }
        let target = 10.0_f64.powf(db / 20.0);
        if self.gain < -60.0 {
            self.gain = target;
        }
        if self.fade < 0.0 {
            self.fade = fade;
        }
        target
    }

    fn advance(&mut self, target: f64, fade: f64, fade_speed: f64) -> f64 {
        self.speed = (self.speed * 0.9999 - 0.01).max(350.0);
        self.gain = (self.gain * self.speed + target) / (self.speed + 1.0);
        self.fade = (self.fade * fade_speed + fade) / (fade_speed + 1.0);
        self.gain * self.fade
    }

    pub fn apply(
        &mut self,
        precision: Precision,
        db: f64,
        fade: f64,
        fade_speed: f64,
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let target = self.set_target(db, fade);
        for (l, r) in left.iter_mut().zip(right) {
            let gain = self.advance(target, fade, fade_speed);
            if gain != 1.0 {
                let frame = self.noise.input(*l, *r).map(|x| x * gain);
                [*l, *r] = self.noise.output(frame, precision);
            }
        }
    }
}
