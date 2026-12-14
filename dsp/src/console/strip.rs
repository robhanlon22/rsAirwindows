//! Faders and nonlinear stages shared by ConsoleR and ConsoleX3.
use super::purest::{self, Compensation};

// Each smoother holds [target, previous, oldest, output].
pub(crate) fn latch(controls: &mut [f64]) {
    for slot in controls.chunks_exact_mut(4) {
        slot[2] = slot[1];
        slot[1] = slot[0];
    }
}

pub(crate) fn interpolate(controls: &mut [f64], phase: f64, hold: bool) {
    let a = (1.0 - phase) * (1.0 - phase);
    let b = 2.0 * (1.0 - phase) * phase;
    let c = phase * phase;
    for slot in controls.chunks_exact_mut(4) {
        if !hold || slot[3] != slot[0] {
            slot[3] = (slot[1] + slot[2] * a + slot[1] * b + slot[0] * c) * 0.5;
        }
    }
}

#[derive(Debug, Default)]
pub(crate) struct Transfer {
    // Buss decoding and channel encoding share a history when switching modes.
    console: Compensation,
    saturation: Compensation,
}

impl Transfer {
    fn shape(&mut self, dry: f64, exponent: f64, bounded: bool) -> f64 {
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
        if bounded {
            change = change.clamp(-1.0, 1.0);
        }
        self.console.correct(change, shaped)
    }

    pub(crate) fn decode(&mut self, dry: f64, mode: f64, bounded: bool) -> f64 {
        let shaped = self.shape(dry, 0.6180339887498949, bounded);
        let wet = (mode - 0.5) * 2.0;
        if mode < 1.0 {
            dry * (1.0 - wet) + shaped * wet
        } else {
            shaped
        }
    }

    pub(crate) fn encode(&mut self, dry: f64, mode: f64, bounded: bool) -> f64 {
        let shaped = self.shape(dry, 1.618033988749895, bounded);
        if mode > 0.0 {
            shaped * (1.0 - mode * 2.0) + dry * (mode * 2.0)
        } else {
            shaped
        }
    }

    pub(crate) fn tape(&mut self, dry: f64) -> f64 {
        let shaped = if dry == 0.0 {
            dry
        } else {
            let x = dry.clamp(-1.0, 1.0) * 1.27;
            let weave = x.abs().sqrt();
            purest::sine_series(x * weave) / weave
        };
        self.saturation.apply(dry, shaped)
    }

    pub(crate) fn drive(&mut self, dry: f64) -> f64 {
        self.saturation.apply(dry, crate::clip::soft_saturate(dry))
    }
}

#[derive(Debug, Default)]
pub(crate) struct RetroBass {
    bass: f64,
    compensation: Compensation,
}

impl RetroBass {
    pub(crate) fn process(&mut self, x: f64, amount: f64) -> f64 {
        self.bass = self.bass * (1.0 - amount) + x * amount;
        let mut sample = x;
        if self.bass.abs() > 1.18e-37 {
            let gain = self.bass * 0.96;
            let v = x * gain;
            let biased = (v * v * -0.166666666666666 * (v * v) + v) / gain;
            sample = self.compensation.apply(x, biased);
        }
        sample - self.bass * 0.92
    }
}
