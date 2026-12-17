//! Octave divider and three-phase excitation shared by the bass synthesizers.
use crate::{clip, math, noise};

/// Pull a bass resonator toward zero. The usual DC correction is a fixed
/// step. Limit it to half the remaining amplitude to keep small samples
/// from changing sign or falling into a dead zone.
#[inline]
pub fn discharge(sample: f64, step: f64) -> f64 {
    noise::flush_tiny(sample - (sample * 0.5).clamp(-step, step))
}

#[inline]
pub fn lowpass(state: &mut f64, x: f64, amount: f64) -> f64 {
    *state = noise::flush_tiny(*state * (1.0 - amount) + x * amount);
    *state
}

#[inline]
pub fn highpass(mut sample: f64, history: &mut [f64], cutoff: f64) -> f64 {
    // The oscillator releases its long chains together when the gate
    // closes. Leave the per-stage floor out of this serial dependency.
    for low in history {
        *low = *low * (1.0 - cutoff) + sample * cutoff;
        sample -= *low;
    }
    sample
}

/// The sign of the rectified signal changes once per input period.
/// Tracking and rectification can use different stages of the bass path.
#[derive(Debug, Default)]
pub struct Octave {
    was_negative: bool,
    positive: bool,
}

impl Octave {
    #[inline]
    pub fn track(&mut self, low: f64) {
        if low > 0.0 && self.was_negative {
            self.positive = !self.positive;
        }
        self.was_negative = low <= 0.0;
    }

    #[inline]
    pub fn rectify(&self, input: f64) -> f64 {
        if self.positive {
            input.abs()
        } else {
            -input.abs()
        }
    }
}

/// Weights for one update of a three-phase filter. Blend in A, B, C
/// order even when B or C is active so all callers round the same way.
#[derive(Debug)]
pub struct Phase {
    active: usize,
    weights: [f64; 3],
}

impl Phase {
    #[inline]
    pub fn new(active: usize, spread: f64) -> Self {
        let mut weights = [spread / 2.0; 3];
        weights[active] = 1.0 - spread;
        Self { active, weights }
    }

    pub(crate) fn active(&self) -> usize {
        self.active
    }

    #[inline]
    pub(crate) fn mix(&self, bank: &[f64; 3]) -> f64 {
        let [a, b, c] = self.weights;
        a * bank[0] + b * bank[1] + c * bank[2]
    }

    #[inline]
    pub fn drive(&self, bank: &mut [f64; 3], input: f64, frequency: f64) -> f64 {
        bank[self.active] += input;
        math::cubic_feedback(&mut bank[self.active], frequency);
        let mixed = self.mix(bank);
        bank[self.active] = mixed;
        mixed
    }
}

/// Both voices use the same gate, phase and random spread. Each effect
/// chooses which filters follow the gate and how to drive the octave.
#[derive(Debug)]
pub struct Oscillator {
    gate: f64,
    next: Option<usize>,
}

impl Default for Oscillator {
    fn default() -> Self {
        Self {
            gate: 1.0,
            next: None,
        }
    }
}

impl Oscillator {
    /// Supply all feedback and output memories, excluding the detector's
    /// own input filters. The first sample primes the filters without ringing.
    #[inline]
    pub fn advance<'a>(
        &mut self,
        sidechain: f64,
        seed: u32,
        history: impl IntoIterator<Item = &'a mut f64>,
    ) -> Option<Excitation> {
        self.gate = (self.gate + sidechain.abs() - 0.001).clamp(0.0, 1.0);
        if self.gate < 0.5 {
            // Start with zero slope halfway through release. Otherwise the
            // slowest filters can drive the sub for seconds after input stops.
            let depth = 1.0 - 2.0 * self.gate;
            let keep = 1.0 - depth * depth / 128.0;
            for value in history {
                *value = noise::flush_tiny(*value * keep);
            }
        }
        let Some(active) = self.next else {
            self.next = Some(0);
            return None;
        };
        self.next = Some((active + 1) % 3);
        let spread = f64::from(seed) / noise::UINT_MAX * 0.111;
        Some(Excitation {
            phase: Phase::new(active, spread),
            decay: (1.0 - self.gate) * 1e-5,
        })
    }
}

/// One sample's coefficients for the fundamental and the octave below.
#[derive(Debug)]
pub struct Excitation {
    phase: Phase,
    decay: f64,
}

impl Excitation {
    #[inline]
    pub fn resonate(&self, bank: &mut [f64; 3], drive: f64, frequency: f64) -> f64 {
        let mixed = self.phase.drive(bank, drive, frequency);
        // At minimum voicing the cubic damping nearly vanishes. Limit
        // feedback before it excites the octave and stop decay at zero.
        let limited = clip::soft_limit(mixed, 2.0);
        let signal = (limited.abs() - self.decay).max(0.0).copysign(limited);
        bank[self.phase.active] = signal;
        signal
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_crossings_divide_the_low_band_by_two() {
        let mut octave = Octave::default();
        let signs = [1.0, 0.0, 1.0, -1.0, 1.0].map(|low| {
            octave.track(low);
            octave.rectify(-1.0)
        });
        assert_eq!(signs, [-1.0, -1.0, 1.0, 1.0, -1.0]);
    }
}
