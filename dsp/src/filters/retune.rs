//! Carry a transposed biquad's residual into a new tuning.
//!
//! With zero input the first output is z1. The second depends on
//! both z1 and z2. Changing frequency or Q while reusing both numbers
//! can amplify the filter tail. In the coordinates of
//! the normalized trapezoidal integrators, z1 is a projection and
//! z2 = along * z1 + across * quadrature. Rotate both projections into
//! the new basis, keeping their length or reducing it on a gain cut.
use super::{Coefficients, Section, classic::Mode};
use crate::biquad::TransposedState;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Tuning {
    mode: Mode,
    g: f64,
    q: f64,
}

impl Tuning {
    pub(super) fn new(mode: Mode, frequency: f64, q: f64) -> Self {
        let g = (std::f64::consts::PI * frequency).tan();
        Self { mode, g, q }
    }

    pub(super) fn coefficients(self) -> Coefficients {
        self.mode.coefficients(self.g, self.q)
    }

    #[inline]
    fn basis(self) -> Basis {
        let Self { mode, g, q } = self;
        let square = g * g;
        let norm = (1.0 + square).sqrt() / (1.0 + g / q + square);
        // Expand the two zero-input steps for each numerator. A notch
        // subtracts the band-pass signal from the input, so the two
        // projections change sign together and use the same basis.
        let (along, length, scale) = match mode {
            Mode::Lowpass => {
                let v = 1.0 + g / q;
                let length = v * v + square;
                (1.0 - 2.0 * v / length, length, norm)
            }
            Mode::Highpass => {
                let v = g + q.recip();
                let length = 1.0 + v * v;
                (2.0 * g * v / length - 1.0, length, norm)
            }
            Mode::Bandpass | Mode::Notch => {
                let length = 1.0 + square;
                ((square - 1.0) / length, length, norm / q)
            }
        };
        Basis {
            along,
            across: 2.0 * g / length,
            gain: scale * length.sqrt(),
        }
    }

    // At its center a low- or high-pass has gain Q. The band-pass
    // peaks at unity and the notch has no resonant boost.
    fn boost(self) -> f64 {
        match self.mode {
            Mode::Lowpass | Mode::Highpass => self.q.max(1.0),
            Mode::Bandpass | Mode::Notch => 1.0,
        }
    }

    fn downstream_gain(self, next: Self) -> f64 {
        // The previous resonance only covers part of the new one.
        // Evaluate its band-pass magnitude at the new center frequency.
        let overlap = band_overlap(self.g, next.g, self.q);
        let available = (self.boost() * overlap).max(1.0);
        (available / next.boost()).min(1.0)
    }
}

/// Band-pass magnitude at the new center, using prewarped frequencies.
pub(super) fn band_overlap(previous: f64, next: f64, q: f64) -> f64 {
    let detuning = q * (previous / next - next / previous);
    (1.0 + detuning * detuning).sqrt().recip()
}

#[derive(Debug, Clone, Copy)]
struct Basis {
    along: f64,
    across: f64,
    gain: f64,
}

/// Change coordinates while preserving the next residual sample and
/// the component in quadrature. Neither projection can gain energy.
pub(super) struct Transition {
    from: Basis,
    to: Basis,
}

impl Transition {
    pub(super) fn new(previous: Tuning, next: Tuning) -> Self {
        Self {
            from: previous.basis(),
            to: next.basis(),
        }
    }

    pub(super) fn gain(&self) -> f64 {
        (self.to.gain / self.from.gain).min(1.0)
    }

    #[inline]
    pub(super) fn apply(&self, channels: &mut [TransposedState; 2], gain: f64) {
        for z in channels {
            let quadrature = (z.z2 - self.from.along * z.z1) / self.from.across;
            z.z2 = gain * (self.to.along * z.z1 + self.to.across * quadrature);
            z.z1 *= gain;
        }
    }
}

/// Carry a tail through a partially mixed stage without boosting it
/// when the new response has more gain than the old one.
pub(super) fn upstream_gain(previous: f64, next: f64, wet: f64) -> f64 {
    let dry = 1.0 - wet;
    ((dry + wet * previous) / (dry + wet * next)).min(1.0)
}

#[derive(Debug, Default, Clone)]
pub(super) struct History(Option<(Tuning, Basis)>);

impl History {
    pub(super) fn changes_mode(&self, next: Tuning) -> bool {
        self.0.is_some_and(|(old, _)| old.mode != next.mode)
    }
    pub(super) fn retune(&mut self, next: Tuning, stages: &mut [Section]) {
        if self.0.is_some_and(|(old, _)| old == next) {
            return;
        }
        // The old basis is exactly the destination of the previous
        // transition, including on an interleaved one-sample edit.
        let to = next.basis();
        let Some((old, from)) = self.0.replace((next, to)) else {
            return;
        };
        let change = Transition { from, to };
        let mut gain = change.gain();
        let carry = if stages.len() > 1 {
            old.downstream_gain(next)
        } else {
            1.
        };
        for stage in stages.iter_mut().rev() {
            change.apply(&mut stage.history, gain);
            // Earlier stages must also pass through the retuned stages
            // downstream. Independent phases each get their own history.
            gain *= carry;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changing_tuning_cannot_increase_integrator_energy_on_silence() {
        let tunings = [Mode::Lowpass, Mode::Highpass, Mode::Bandpass, Mode::Notch]
            .into_iter()
            .flat_map(|mode| {
                [0.0001, 0.17, 0.499]
                    .into_iter()
                    .flat_map(move |frequency| {
                        [0.01, 0.707, 30.0].map(|q| Tuning::new(mode, frequency, q))
                    })
            })
            .collect::<Vec<_>>();
        for &old in &tunings {
            for &next in &tunings {
                let from = old.basis();
                let to = next.basis();
                let mut history = History(Some((old, from)));
                let mut stage = Section::default();
                for (i, z) in stage.history.iter_mut().enumerate() {
                    let (x, y) = if i == 0 { (0.6, 0.8) } else { (-0.8, 0.6) };
                    z.z1 = from.gain * x;
                    z.z2 = from.gain * (from.along * x + from.across * y);
                }
                let initial = stage.history;
                history.retune(next, std::slice::from_mut(&mut stage));
                if old == next {
                    assert_eq!(stage.history, initial);
                }
                let energy = |z: &TransposedState| {
                    let y = (z.z2 - to.along * z.z1) / to.across;
                    (z.z1 * z.z1 + y * y) / (to.gain * to.gain)
                };
                let coefficients = next.coefficients();
                for _ in 0..4 {
                    for z in &mut stage.history {
                        let before = energy(z);
                        assert!(before <= 1.0 + 1e-8, "{old:?} to {next:?}: {before}");
                        z.filter(0.0, coefficients);
                        assert!(energy(z) <= before + 1e-8);
                    }
                }
            }
        }
    }
}
