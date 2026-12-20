//! Algorithms shared by Ditherbox and their standalone effects.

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
    pub fn offset(&mut self, phase: Phase, tick: bool) -> f64 {
        if tick {
            self.0 = self.0.wrapping_add(1);
        }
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

/// Listen to the difference between two consecutive input samples.
pub fn slew_only(sample: f64, previous: f64) -> f64 {
    slew_at_scale(sample, previous, 1.)
}

/// Express the slope between adjacent samples in units per 1/44100 s.
pub fn slew_at_scale(sample: f64, previous: f64, scale: f64) -> f64 {
    let delta = sample - previous;
    (delta * (std::f64::consts::LN_10 * scale)).clamp(-1.0, 1.0)
}

#[derive(Debug, Default)]
pub struct SubsOnly {
    stages: [f64; 26],
}

impl SubsOnly {
    pub fn amount(rate: f64) -> f64 {
        // Repeating a small cutoff error through all 26 stages is
        // audible even at bass frequencies.
        crate::linked::pole_rate(2250.0 / 44100.0, crate::math::scale(rate))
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
    previous_envelope: f64,
    previous_output: f64,
}

impl Silhouette {
    fn angle(sample: f64) -> f64 {
        use crate::clip::SINE_LIMIT as HALF_PI;
        (sample.abs() * HALF_PI).min(HALF_PI)
    }

    pub fn process(&mut self, sample: f64, seed: &mut u32) -> f64 {
        // Two independent noise draws follow the current and previous envelopes.
        let envelope = 1.0 - Self::angle(sample).cos();
        let draw = |seed: u32| (f64::from(seed) / noise::UINT_MAX - 0.5) * 2.0;
        let current = draw(*seed) * envelope.abs();
        noise::xorshift(seed);
        let smoothed = current + draw(*seed) * self.previous_envelope;
        self.previous_envelope = envelope;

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
