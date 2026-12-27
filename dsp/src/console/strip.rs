//! Control ramps, pan laws and correction stages shared by console plug-ins.
use super::purest::{self, Compensation};
use crate::{math, ramp::Ramp};

/// ConsoleR and ConsoleX3 weight the middle point twice.
#[inline]
pub(super) fn interpolate(oldest: f64, previous: f64, target: f64, phase: f64) -> f64 {
    let a = (1.0 - phase) * (1.0 - phase);
    let b = 2.0 * (1.0 - phase) * phase;
    let c = phase * phase;
    (previous + oldest * a + previous * b + target * c) * 0.5
}

/// A console control that moves between block targets. The first block
/// uses the loaded value, including zero, from its first sample.
#[derive(Debug, Default, Clone, Copy)]
pub struct LinearControl {
    previous: f64,
    target: f64,
    initialized: bool,
    partial: Option<f64>,
}

impl LinearControl {
    /// A repeated target still starts at the end of the preceding
    /// partial ramp when the host splits a callback.
    pub(super) fn hold(&mut self) {
        self.set(self.target);
    }

    pub fn set(&mut self, target: f64) {
        self.previous = if self.initialized {
            self.partial.take().unwrap_or(self.target)
        } else {
            target
        };
        self.target = target;
        self.initialized = true;
    }

    pub fn at(&mut self, ramp: Ramp) -> f64 {
        let value = ramp.between_or_hold(self.previous, self.target);
        if ramp.partial_end {
            self.partial = Some(value);
        }
        value
    }

    /// Console faders are linear in the control domain, then shaped
    /// around unity after interpolation.
    pub fn gain(&mut self, ramp: Ramp) -> f64 {
        fader_gain(self.at(ramp))
    }
}

/// Multiplier for one pass through H's tone bank or X2's equalizer.
pub fn tone_gain(control: f64) -> f64 {
    let x = (control - 0.5) * 2.0;
    1.0 + x * x.abs() * x.abs()
}

pub fn fader_gain(gain: f64) -> f64 {
    if gain > 1.0 {
        gain * gain
    } else {
        1.0 - (1.0 - gain).powf(2.0)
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
    pub fn apply(&mut self, [left, right]: [f64; 2], gain: f64, ramp: Ramp) -> [f64; 2] {
        Self::scale([left, right], gain, self.0.at(ramp))
    }

    pub fn at_position(input: [f64; 2], gain: f64, position: f64) -> [f64; 2] {
        Self::scale(input, gain, position * Self::ANGLE)
    }

    #[inline]
    pub(super) fn angle(&mut self, ramp: Ramp) -> f64 {
        self.0.at(ramp)
    }

    pub(super) fn scale([left, right]: [f64; 2], gain: f64, angle: f64) -> [f64; 2] {
        let [l, r] = Self::weights(angle);
        [left * l * gain, right * r * gain]
    }

    pub(super) fn weights(angle: f64) -> [f64; 2] {
        [(Self::ANGLE - angle).sin(), angle.sin()]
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

    pub(super) fn reset_tape(&mut self) {
        self.saturation = Compensation::default();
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
pub struct RetroBass<C = Compensation> {
    bass: f64,
    compensation: C,
}

impl RetroBass {
    pub fn process(&mut self, x: f64, amount: f64) -> f64 {
        let previous = math::release_near_dc(self.bass, amount);
        self.bass = previous * (1.0 - amount) + x * amount;
        retro(x, self.bass, |shaped| self.compensation.apply(x, shaped))
    }
}

impl RetroBass<crate::clip::TimedCompensation> {
    pub fn prepare(&mut self, rate: f64) {
        self.compensation.prepare(rate, 44100.);
    }
    pub fn process_at(&mut self, x: f64, pole: math::Lowpass) -> f64 {
        let bass = pole.process(&mut self.bass, x);
        retro(x, bass, |shaped| self.compensation.apply(x, shaped))
    }
}

// ConsoleR runs at its design rate, while standalone RetroBass keeps
// the native signal and adjusts both the feedback and derivative taps.
#[inline]
fn retro(x: f64, bass: f64, compensate: impl FnOnce(f64) -> f64) -> f64 {
    let sample = if bass.abs() > 1.18e-37 {
        compensate(super::curve::bias(x, bass * 0.96))
    } else {
        x
    };
    sample - bass * 0.92
}
