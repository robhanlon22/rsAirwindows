//! Control ramps, pan laws and correction stages shared by console plug-ins.
use super::purest::{self, Compensation};
use crate::{math, ramp::Ramp};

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
#[derive(Debug, Clone, Copy)]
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

/// A console control that moves between block targets. The first block
/// uses the loaded value, including zero, from its first sample.
#[derive(Debug, Default, Clone, Copy)]
pub struct LinearControl {
    previous: f64,
    target: f64,
    initialized: bool,
}

impl LinearControl {
    pub fn set(&mut self, target: f64) {
        self.previous = if self.initialized {
            self.target
        } else {
            target
        };
        self.target = target;
        self.initialized = true;
    }

    pub fn at(self, ramp: Ramp) -> f64 {
        ramp.between(self.previous, self.target)
    }

    /// Console faders are linear in the control domain, then shaped
    /// around unity after interpolation.
    pub fn gain(self, ramp: Ramp) -> f64 {
        let gain = self.at(ramp);
        if gain > 1.0 {
            gain * gain
        } else {
            1.0 - (1.0 - gain).powf(2.0)
        }
    }
}

#[derive(Debug, Default)]
pub struct Pan(LinearControl);

impl Pan {
    #[expect(
        clippy::approx_constant,
        reason = "Preserve the rounded pan angle common to these consoles"
    )]
    const ANGLE: f64 = 1.57079633;

    pub fn set(&mut self, pan: f64) {
        self.0.set(pan * Self::ANGLE);
    }

    #[inline]
    pub fn apply(&self, [left, right]: [f64; 2], gain: f64, ramp: Ramp) -> [f64; 2] {
        let angle = self.0.at(ramp);
        [
            left * (Self::ANGLE - angle).sin() * gain,
            right * angle.sin() * gain,
        ]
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
    fn compensate(&mut self, dry: f64, shaped: f64, correction: Correction) -> f64 {
        let mut change = dry - shaped;
        // ConsoleR bounds the change so a post-EQ overload cannot pollute
        // the next mode's input correction.
        if matches!(correction, Correction::Limited) {
            change = change.clamp(-1.0, 1.0);
        }
        self.console.correct(change, shaped)
    }

    pub(super) fn decode(&mut self, dry: f64, mode: f64, correction: Correction) -> f64 {
        let shaped = self.compensate(dry, super::curve::power_decode(dry), correction);
        let wet = (mode - 0.5) * 2.0;
        if mode < 1.0 {
            dry * (1.0 - wet) + shaped * wet
        } else {
            shaped
        }
    }

    pub(super) fn encode(&mut self, dry: f64, mode: f64, correction: Correction) -> f64 {
        let shaped = self.compensate(dry, super::curve::power_encode(dry), correction);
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
        let previous = math::release_near_dc(self.bass, amount);
        self.bass = previous * (1.0 - amount) + x * amount;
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
