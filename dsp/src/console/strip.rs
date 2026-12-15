//! Controls, filters and transfer stages shared by the ConsoleR and ConsoleX families.
use super::purest::{self, Compensation};
use crate::ramp::Ramp;

/// A succession of large cutoff jumps can excite the same resonator
/// over and over, even without a signal. Count relative movement, allowing
/// one full sweep to settle every 16 processed samples.
#[derive(Debug, Default)]
pub(super) struct Retune {
    previous: f64,
    travel: f64,
}
impl Retune {
    #[inline]
    pub(super) fn advance(&mut self) {
        self.travel = (self.travel - 1.0 / 16.0).max(0.0);
    }

    /// A single move or a round trip keeps the full tail. During repeated
    /// sweeps, preserve the phase but reduce both integrators together in
    /// proportion to the ratio between the old and new cutoff periods.
    pub(super) fn gain(&mut self, cutoff: f64) -> f64 {
        let old = std::mem::replace(&mut self.previous, cutoff);
        if old == 0.0 || old == cutoff {
            return 1.0;
        }
        let ratio = old.min(cutoff) / old.max(cutoff);
        self.travel = (self.travel + (1.0 - ratio)).min(3.0);
        if self.travel > 2.0 { ratio } else { 1.0 }
    }
}

/// Control points for one quadratic smoothing cycle and its current output.
#[derive(Debug, Default, Clone, Copy)]
pub(super) struct ControlHistory {
    target: f64,
    previous: f64,
    oldest: f64,
    output: f64,
}

impl ControlHistory {
    pub(super) fn new(initial: f64) -> Self {
        Self {
            target: initial,
            previous: initial,
            oldest: initial,
            output: initial,
        }
    }

    pub(super) fn output(self) -> f64 {
        self.output
    }

    pub(super) fn latch(&mut self, target: f64) {
        self.oldest = self.previous;
        self.previous = self.target;
        self.target = target;
    }

    pub(super) fn interpolate(&mut self, phase: f64) {
        let a = (1.0 - phase) * (1.0 - phase);
        let b = 2.0 * (1.0 - phase) * phase;
        let c = phase * phase;
        self.output = (self.previous + self.oldest * a + self.previous * b + self.target * c) * 0.5;
    }

    // ConsoleR holds a value that has reached its target. ConsoleX3
    // evaluates the curve on every sample, even when the endpoints match.
    pub(super) fn follow(&mut self, target: f64, phase: f64) -> f64 {
        if phase == 0.0 {
            self.latch(target);
        }
        if self.output != self.target {
            self.interpolate(phase);
        }
        self.output
    }
}

#[derive(Debug, Clone, Copy)]
pub(super) struct LinearControl {
    previous: f64,
    target: f64,
}

impl LinearControl {
    pub(super) fn new(initial: f64) -> Self {
        Self {
            previous: initial,
            target: initial,
        }
    }

    pub(super) fn set(&mut self, target: f64) {
        self.previous = self.target;
        self.target = target;
    }

    pub(super) fn at(self, ramp: Ramp) -> f64 {
        ramp.between(self.previous, self.target)
    }

    pub(super) fn gain(self, ramp: Ramp) -> f64 {
        let gain = self.at(ramp);
        if gain > 1.0 {
            gain * gain
        } else {
            1.0 - (1.0 - gain).powf(2.0)
        }
    }
}

#[derive(Debug, Default)]
pub(super) struct Pole {
    angle: f64,
    position: f64,
}
impl Pole {
    pub(super) fn filter(&mut self, input: f64, frequency: f64) -> f64 {
        self.angle = self.angle * (1.0 - frequency) + (input - self.position) * frequency;
        let prediction = (self.position + self.angle * frequency) * (1.0 - frequency);
        let output = prediction + input * frequency;
        self.position = prediction + output * frequency;
        output
    }
}

#[derive(Debug, Default)]
pub(super) struct Filter {
    poles: [Pole; 28],
    active: bool,
}
impl Filter {
    fn bypass(&mut self) {
        if self.active {
            *self = Self::default();
        }
    }

    #[inline]
    pub(super) fn highpass(&mut self, mut sample: f64, frequency: f64, count: usize) -> f64 {
        if frequency <= 0.0 {
            self.bypass();
            return sample;
        }
        self.active = true;
        let mut low = sample;
        for pole in &mut self.poles[..count] {
            low = pole.filter(low, frequency);
            sample -= low * (1.0 / count as f64);
        }
        sample
    }

    #[inline]
    pub(super) fn lowpass(&mut self, mut sample: f64, frequency: f64, count: usize) -> f64 {
        if frequency >= 1.0 {
            self.bypass();
            return sample;
        }
        self.active = true;
        for pole in &mut self.poles[..count] {
            sample = pole.filter(sample, frequency);
        }
        sample
    }
}

#[derive(Debug, Clone, Copy)]
pub(super) enum Correction {
    Raw,
    Limited,
}

#[derive(Debug, Default)]
pub(super) struct Transfer {
    // Buss decoding and channel encoding share a history when switching modes.
    console: Compensation,
    saturation: Compensation,
}

impl Transfer {
    fn shape(&mut self, dry: f64, exponent: f64, correction: Correction) -> f64 {
        let shaped = if dry.abs() > 1.0 {
            dry.signum()
        } else if dry > 0.0 {
            -((-dry).ln_1p() * exponent).exp_m1()
        } else if dry < 0.0 {
            (dry.ln_1p() * exponent).exp_m1()
        } else {
            dry
        };
        let mut change = dry - shaped;
        // ConsoleR bounds the change so a post-EQ overload cannot pollute
        // the next mode's input correction.
        if matches!(correction, Correction::Limited) {
            change = change.clamp(-1.0, 1.0);
        }
        self.console.correct(change, shaped)
    }

    pub(super) fn decode(&mut self, dry: f64, mode: f64, correction: Correction) -> f64 {
        let shaped = self.shape(dry, 0.6180339887498949, correction);
        let wet = (mode - 0.5) * 2.0;
        if mode < 1.0 {
            dry * (1.0 - wet) + shaped * wet
        } else {
            shaped
        }
    }

    pub(super) fn encode(&mut self, dry: f64, mode: f64, correction: Correction) -> f64 {
        let shaped = self.shape(dry, 1.618033988749895, correction);
        if mode > 0.0 {
            shaped * (1.0 - mode * 2.0) + dry * (mode * 2.0)
        } else {
            shaped
        }
    }

    pub(super) fn tape(&mut self, dry: f64) -> f64 {
        let shaped = if dry == 0.0 {
            dry
        } else {
            let x = dry.clamp(-1.0, 1.0) * 1.27;
            let weave = x.abs().sqrt();
            purest::sine_series(x * weave) / weave
        };
        self.saturation.apply(dry, shaped)
    }

    pub(super) fn drive(&mut self, dry: f64) -> f64 {
        self.saturation.apply(dry, crate::clip::soft_saturate(dry))
    }
}

#[derive(Debug, Default)]
pub struct RetroBass {
    bass: f64,
    compensation: Compensation,
}

impl RetroBass {
    pub fn process(&mut self, x: f64, amount: f64) -> f64 {
        self.bass = self.bass * (1.0 - amount) + x * amount;
        let mut sample = x;
        if self.bass.abs() > 1.18e-37 {
            let biased = super::curve::bias(x, self.bass * 0.96);
            sample = self.compensation.apply(x, biased);
        }
        sample - self.bass * 0.92
    }
}

#[cfg(test)]
mod tests {
    use super::ControlHistory;

    #[test]
    fn only_rapid_repeated_sweeps_dissipate_the_history() {
        let mut retune = super::Retune::default();
        assert_eq!(retune.gain(0.025), 1.0);
        assert_eq!(retune.gain(0.4), 1.0);
        retune.advance();
        assert_eq!(retune.gain(0.025), 1.0);
        retune.advance();
        assert_eq!(retune.gain(0.4), 0.0625);
        for _ in 0..48 {
            retune.advance();
        }
        assert_eq!(retune.gain(0.025), 1.0);
    }

    #[test]
    fn returning_to_the_held_value_preserves_the_previous_control_point() {
        let mut control = ControlHistory::new(0.5);
        assert_eq!(control.follow(1.0, 0.0), 0.5);
        assert_eq!(control.follow(0.5, 0.0), 0.5);
        // ConsoleX3 still uses the previous peak in its interpolation.
        control.interpolate(0.0);
        assert_eq!(control.output(), 0.75);
        control.interpolate(0.5);
        assert_eq!(control.output(), 0.875);
    }
}
