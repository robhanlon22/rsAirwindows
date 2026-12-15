//! State-variable filters in Dattorro, Donut and Suzan. Resonance sets
//! both the damping in the band integrator and the gain of the output.
use crate::{biquad::bound_pair, ramp::Ramp};

#[derive(Debug, Clone, Copy)]
#[must_use]
pub struct Tuning {
    frequency: f64,
    damping: f64,
    pub output: f64,
}

impl Default for Tuning {
    fn default() -> Self {
        Self {
            frequency: 0.5,
            damping: 0.5,
            output: 1.0,
        }
    }
}

impl Tuning {
    pub fn new([frequency, resonance, output]: [f64; 3], scale: f64, ceiling: f64) -> Self {
        let damping = (1.0 - resonance).powf(2.0).max(0.001);
        Self {
            frequency: frequency.powf(scale + 1.0) * ceiling,
            damping,
            output: output / damping.sqrt(),
        }
    }

    pub fn interpolate(self, target: Self, ramp: Ramp) -> Self {
        Self {
            frequency: ramp.between(self.frequency, target.frequency),
            damping: ramp.between(self.damping, target.damping),
            output: ramp.between(self.output, target.output),
        }
    }

    /// Donut modulates the poles after interpolation and keeps the output
    /// compensation tied to the unmodulated resonance.
    pub fn modulate(self, frequency: f64, damping: f64, range: [f64; 2]) -> Self {
        Self {
            frequency: (self.frequency + frequency).clamp(range[0], range[1]),
            damping: (self.damping + damping).clamp(0.001, 1.0),
            output: self.output,
        }
    }
}

#[derive(Debug, Default)]
pub struct Section {
    low: f64,
    band: f64,
}

impl Section {
    pub fn band(&self) -> f64 {
        self.band
    }

    /// Suzan's third low integrator takes its input from the preceding band.
    pub fn step_with_band(&mut self, input: f64, tuning: Tuning, band: f64) -> f64 {
        let Tuning {
            frequency, damping, ..
        } = tuning;
        self.low += frequency * band;
        self.band += frequency * (damping * input - self.low - damping * self.band);
        // At high cutoff, alternating damping can pump both integrators.
        // Scale the pair together so their relative phase is retained.
        bound_pair::<16>(&mut self.low, &mut self.band);
        self.low
    }

    pub fn step(&mut self, input: f64, tuning: Tuning) -> f64 {
        self.step_with_band(input, tuning, self.band)
    }

    pub fn process(&mut self, input: f64, tuning: Tuning) -> f64 {
        let low = self.step(input, tuning);
        (low - (self.band * 0.5).sin()) * tuning.output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn external_band_changes_only_the_low_integrator_source() {
        let mut section = Section {
            low: 0.25,
            band: 0.5,
        };
        let low = section.step_with_band(0.0, Tuning::default(), -0.25);
        assert_eq!(low, 0.125);
        assert_eq!(section.band(), 0.3125);
    }
}
