//! Three driven band-pass sections used by Parametric, BiquadStack and Console X.
//! The caller owns the frequency mapping, automation and history limits.
use super::{Bandpass, Coefficients, MovingSection, limits::THREE};
use crate::ramp::Ramp;

#[derive(Debug, Default, Clone, Copy)]
#[must_use]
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

/// Mix a parallel EQ return without limiting the direct signal. Preserve
/// the full 8x nominal boost of the three-stage filter. Increasing Wet
/// still scales the return linearly during a resonant overload.
#[inline]
pub fn mix(input: [f64; 2], bands: [f64; 2], wet: f64) -> [f64; 2] {
    std::array::from_fn(|ch| input[ch] + crate::clip::soft_limit(bands[ch], 8.0) * wet)
}

#[derive(Debug, Default)]
pub struct Band {
    stages: [MovingSection; 3],
}

impl Band {
    /// Move each section's residuals at the rate its poles change.
    /// Drive also affects Q, even when the frequency stays fixed.
    pub fn retune(&mut self, tuning: &Tuning) {
        for (stage, coefficients) in self.stages.iter_mut().zip(tuning.coefficients) {
            stage.retune(coefficients);
        }
    }

    pub fn process(&mut self, input: [f64; 2], tuning: &Tuning) -> [f64; 2] {
        let mut frame = input.map(|x| x * tuning.level.abs());
        for (stage, coefficients) in self.stages.iter_mut().zip(tuning.coefficients) {
            frame = std::array::from_fn(|ch| {
                let x = frame[ch];
                let driven = coefficients.driven_bandpass(x, tuning.drive);
                stage.state.history[ch].bandpass(x, driven)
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
        for stage in &mut self.stages {
            stage.state.bound::<LIMIT>();
        }
    }
}
