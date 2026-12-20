//! State-variable filters in Dattorro, Donut and Suzan. Resonance sets
//! both the damping in the band integrator and the gain of the output.
use crate::{biquad::bound_pair, math, ramp::Ramp};

#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Tuning {
    frequency: f64,
    damping: f64,
    pub output: f64,
}

impl Tuning {
    pub fn new(controls: [f64; 3], scale: f64, ceiling: f64) -> Self {
        Self::design(controls, ceiling).at_scale(scale).0
    }

    pub fn design([frequency, resonance, output]: [f64; 3], ceiling: f64) -> Self {
        let damping = (1.0 - resonance).powf(2.0).max(0.001);
        Self {
            frequency: frequency.powf(2.0) * ceiling,
            damping,
            output: output / damping.sqrt(),
        }
    }

    /// Match the center of the damped pair. At the design rate the
    /// half-angle sine is f / sqrt(4 - 2 f d). Divide that angle by
    /// the rate ratio and solve the same quadratic for the new f.
    /// The low integrator uses the previous band sample. Compensate
    /// the change of half a step only at the output, never in feedback.
    #[inline]
    pub fn at_scale(mut self, scale: f64) -> (Self, f64) {
        if scale == 1. {
            return (self, 0.);
        }
        let f = self.frequency;
        let d = self.damping;
        let half = (f / (4. - 2. * f * d).sqrt()).asin();
        let s = (half / scale).sin();
        let x = d * s;
        self.frequency = s * ((4. + x * x).sqrt() - x);
        (self, 0.5 * (f - self.frequency))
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
    // L' = L + f B. At zero input the energy
    // (L + f B/2)² + (1 - f d/2 - f²/4) B²
    // decreases by f d (B + B')² / 2. This weight stays positive
    // through the highest cutoff (1.225) and damping (1).
    fn band_weight(self) -> f64 {
        1.0 - self.frequency * (0.5 * self.damping + 0.25 * self.frequency)
    }

    /// Map the low and band integrators into this sample's tuning.
    /// Ignore rounding in a ramp between identical endpoints.
    pub fn change(self, previous: &mut Option<Self>) -> Option<Change> {
        let old = previous.replace(self)?;
        if (self.frequency - old.frequency).abs() <= 2.0 * f64::EPSILON
            && (self.damping - old.damping).abs() <= 2.0 * f64::EPSILON
        {
            return None;
        }
        let ratio = self.band_weight() / old.band_weight();
        // Keep both total energy and the band amplitude from growing.
        // Rising resonance also increases the makeup gain.
        let power = 1.0_f64.min(ratio).min(self.damping / old.damping);
        Some(Change {
            from: old.frequency,
            to: self.frequency,
            gain: power.sqrt(),
            band_gain: (power / ratio).sqrt(),
        })
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Change {
    from: f64,
    to: f64,
    gain: f64,
    band_gain: f64,
}

impl Change {
    pub fn apply(self, section: &mut Section) {
        let midpoint = section.low + 0.5 * self.from * section.band;
        section.band *= self.band_gain;
        section.low = self.gain * midpoint - 0.5 * self.to * section.band;
    }

    /// Suzan integrates the preceding band's current sample. With an
    /// unchanged cutoff its last low is one step ahead of the second.
    pub fn follow(self, preceding: &Section, last: &mut Section) {
        last.low = preceding.low + self.to * preceding.band;
        last.band *= self.gain;
    }
}

#[derive(Debug, Default)]
pub struct Filter {
    section: Section,
    previous: Option<Tuning>,
}

impl Filter {
    pub fn process(&mut self, input: f64, tuning: Tuning) -> f64 {
        self.process_aligned(input, tuning, 0.)
    }

    pub fn process_aligned(&mut self, input: f64, tuning: Tuning, shift: f64) -> f64 {
        if let Some(change) = tuning.change(&mut self.previous) {
            change.apply(&mut self.section);
        }
        let low = self.section.step(input, tuning);
        (low - shift * self.section.band - (self.section.band * 0.5).sin()) * tuning.output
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
        if frequency < math::NEAR_DC {
            self.low = math::release_near_dc(self.low, frequency);
            self.band = math::release_near_dc(self.band, frequency);
        }
        bound_pair::<16>(&mut self.low, &mut self.band);
        self.low
    }

    pub fn step(&mut self, input: f64, tuning: Tuning) -> f64 {
        self.step_with_band(input, tuning, self.band)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tuning_and_the_next_silent_step_cannot_increase_filter_energy() {
        let settings = [0.0, 0.004, 0.02, 0.1, 0.5, 0.9, 1.0, 1.22, 1.225]
            .into_iter()
            .flat_map(|frequency| {
                [0.001, 0.1, 0.5, 1.0].map(|damping| Tuning {
                    frequency,
                    damping,
                    output: 1.0,
                })
            })
            .collect::<Vec<_>>();
        let energy = |z: &Section, t: Tuning| {
            z.low * (z.low + t.frequency * z.band)
                + (1.0 - t.frequency * t.damping * 0.5) * z.band.powi(2)
        };
        for &old in &settings {
            for &next in &settings {
                for band in [-1., -0.5, 0., 0.5, 1.] {
                    let mut z = Section { low: 0.25, band };
                    let initial = energy(&z, old);
                    if let Some(change) = next.change(&mut Some(old)) {
                        change.apply(&mut z);
                    }
                    assert!(z.band.abs() <= band.abs());
                    let carried = energy(&z, next);
                    assert!(carried <= initial + 1e-14);
                    assert!(carried / next.damping <= initial / old.damping + 1e-11);
                    z.step(0., next);
                    assert!(energy(&z, next) <= carried + 1e-14);
                }
            }
        }
    }

    #[test]
    fn the_coupled_low_stays_one_band_step_ahead() {
        let mut second = Section::default();
        let mut third = Section::default();
        let mut previous = None;
        for (i, frequency) in [0.95, 0.01, 0.01, 0.7, 1.0, 0.2].into_iter().enumerate() {
            let t = Tuning::new([frequency, 0.25, 1.0], 1., 1.22);
            if let Some(change) = t.change(&mut previous) {
                change.apply(&mut second);
                change.follow(&second, &mut third);
            }
            let low = second.step(if i == 0 { 0.1 } else { 0. }, t);
            let band = second.band();
            let output = third.step_with_band(low, t, band);
            assert_eq!(output, low + t.frequency * band);
        }
    }

    #[test]
    fn external_band_changes_only_the_low_integrator_source() {
        let mut section = Section {
            low: 0.25,
            band: 0.5,
        };
        let tuning = Tuning {
            frequency: 0.5,
            damping: 0.5,
            output: 1.0,
        };
        let low = section.step_with_band(0.0, tuning, -0.25);
        assert_eq!(low, 0.125);
        assert_eq!(section.band(), 0.3125);
    }
}
