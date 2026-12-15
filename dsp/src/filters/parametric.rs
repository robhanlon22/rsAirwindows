//! Three driven band-pass sections used by Parametric, BiquadStack and Console X.
//! The caller owns the frequency mapping, automation and history limits.
use super::{Bandpass, Coefficients, limits::THREE};
use crate::{biquad::TransposedState, ramp::Ramp};

#[derive(Debug, Default, Clone, Copy)]
pub struct Tuning {
    level: f64,
    drive: f64,
    coefficients: [Coefficients; 3],
}

impl Tuning {
    pub fn new(frequency: f64, drive: f64, resonance: f64) -> Self {
        let q = 0.5 + drive * 0.5 + frequency.sqrt() - (1.0 - (1.0 - resonance).powf(2.0))
            + 0.5
            + drive * 0.5;
        let level = drive * 2.0 - 1.0;
        Self {
            level: if level > 0.0 { level * 2.0 } else { level },
            drive,
            coefficients: THREE.map(|scale| Coefficients::tune::<Bandpass>(frequency, q * scale)),
        }
    }

    pub fn is_initialized(&self) -> bool {
        self.coefficients[0].feedforward[0] != 0.0
    }

    /// BiquadStack steps drive immediately while ramping level and coefficients.
    pub fn interpolate(&self, target: &Self, ramp: Ramp) -> Self {
        Self {
            level: ramp.between(self.level, target.level),
            drive: target.drive,
            coefficients: std::array::from_fn(|i| {
                self.coefficients[i].interpolate(target.coefficients[i], ramp)
            }),
        }
    }
}

#[derive(Debug, Default)]
pub struct Band {
    stages: [[TransposedState; 2]; 3],
}

impl Band {
    pub fn process(&mut self, input: [f64; 2], tuning: &Tuning) -> [f64; 2] {
        let mut frame = input.map(|x| x * tuning.level.abs());
        for (stage, coefficients) in self.stages.iter_mut().zip(tuning.coefficients) {
            frame = std::array::from_fn(|ch| {
                let x = frame[ch];
                let feed = (coefficients.feedforward[0] * (1.0 + x * tuning.drive))
                    .abs()
                    .min(1.0);
                let driven = Coefficients {
                    feedforward: [feed, 0.0, -feed],
                    feedback: coefficients.feedback,
                };
                stage[ch].bandpass(x, driven)
            });
        }
        frame.map(|x| {
            let out = x * tuning.level;
            if tuning.level > 1.0 {
                out * tuning.level
            } else {
                out
            }
        })
    }

    pub fn bound<const LIMIT: u16>(&mut self) {
        for channel in self.stages.iter_mut().flatten() {
            channel.bound::<LIMIT>();
        }
    }
}
