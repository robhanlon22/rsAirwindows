//! Algorithms shared by Ditherbox and their standalone effects.
//! Ditherbox shares its input history between Paul, SlewOnly and Silhouette,
//! and alternates phase every frame even when HighGloss is inactive.

use crate::{dither::Phase, noise};

#[derive(Debug)]
pub struct HighGloss(i32);

impl Default for HighGloss {
    fn default() -> Self {
        Self(99_999_999)
    }
}

impl HighGloss {
    /// A single offset for both channels. Keep the signed 32-bit wrap at
    /// each squaring step and truncate before applying the alternating sign.
    pub fn offset(&mut self, phase: Phase) -> f64 {
        self.0 = self.0.wrapping_add(1);
        let mut residue = self.0;
        for modulus in [170_003, 17_011, 1_709, 173, 17] {
            residue = residue.wrapping_mul(residue) % modulus;
        }
        let step = (f64::from(residue) * 0.0635) as i32;
        f64::from(match phase {
            Phase::Odd => step,
            Phase::Even => -step,
        })
    }
}

pub fn slew_only(sample: f64, previous: &mut f64) -> f64 {
    let delta = sample - std::mem::replace(previous, sample);
    (delta * std::f64::consts::LN_10).clamp(-1.0, 1.0)
}

#[derive(Debug, Default)]
pub struct SubsOnly {
    stages: [f64; 26],
}

impl SubsOnly {
    // The headphone crossfeed in Monitoring reuses the first pole.
    pub fn bass_history(&mut self) -> &mut f64 {
        &mut self.stages[0]
    }

    pub fn amount(rate: f64) -> f64 {
        (2250.0 / 44100.0) / crate::math::scale(rate)
    }

    pub fn process(&mut self, sample: f64, amount: f64) -> f64 {
        let retain = 1.0 - amount;
        let mut gain = 1.42;
        // Only the first low pass sees the full, unclipped input. Back off
        // the boost and limit the signal between each pair of stages.
        let [first, rest @ ..] = &mut self.stages;
        *first = *first * retain + (sample * gain) * amount;
        let mut output = *first;
        for stage in rest {
            gain = (gain - 1.0) * 0.75 + 1.0;
            let input = (output * gain).clamp(-1.0, 1.0);
            *stage = *stage * retain + input * amount;
            output = *stage;
        }
        output.clamp(-1.0, 1.0)
    }
}

#[derive(Debug, Default)]
pub struct Silhouette {
    previous_output: f64,
}

impl Silhouette {
    fn angle(sample: f64) -> f64 {
        use crate::clip::SINE_LIMIT as HALF_PI;
        (sample.abs() * HALF_PI).min(HALF_PI)
    }

    pub fn process(&mut self, sample: f64, previous: &mut f64, seed: &mut u32) -> f64 {
        // Two independent noise draws follow the current and previous envelopes.
        let envelope = 1.0 - Self::angle(sample).cos();
        let draw = |seed: u32| (f64::from(seed) / noise::UINT_MAX - 0.5) * 2.0;
        let current = draw(*seed) * envelope.abs();
        noise::xorshift(seed);
        let smoothed = current + draw(*seed) * previous.abs();
        *previous = if sample > 0.0 { envelope } else { -envelope };

        let magnitude = Self::angle(smoothed).sin();
        let shaped = if smoothed > 0.0 {
            magnitude
        } else {
            -magnitude
        };
        let last = std::mem::replace(&mut self.previous_output, shaped);
        (shaped + last) / 2.0
    }
}
