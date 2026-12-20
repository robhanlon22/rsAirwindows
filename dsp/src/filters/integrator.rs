//! Stereo filters with normalized trapezoidal integrator states.
//!
//! With g = tan(pi * cutoff), divide both integrators by sqrt(1 + g²).
//! This removes the hidden gain near Nyquist before a change of tuning.
//! At fixed controls the transfer function is the original biquad.
use crate::{biquad::bound_pair, ramp::Ramp};

#[derive(Debug, Clone, Copy)]
pub(crate) enum Pass {
    Low,
    High,
    Band,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Tuning {
    band: f64,
    coupling: f64,
    low: f64,
    drive: [f64; 2],
    mix: [f64; 2],
    pub(super) direct: f64,
}

impl Tuning {
    pub(crate) fn lowpass(cutoff: f64, resonance: f64) -> Self {
        Self::from_warped((std::f64::consts::PI * cutoff).tan(), resonance, Pass::Low)
    }

    #[inline]
    fn from_warped(g: f64, resonance: f64, pass: Pass) -> Self {
        let scale = (1.0 + g * g).sqrt();
        let norm = 1.0 / (1.0 + g / resonance + g * g);
        let coupling = g * norm;
        let low = g * g * norm;
        let mut drive = [2.0 * coupling / scale, 2.0 * low / scale];
        let (direct, mix) = match pass {
            Pass::Low => (
                low,
                [coupling * scale, (1.0 + g / resonance) * norm * scale],
            ),
            Pass::High => (
                norm,
                [-(g + resonance.recip()) * norm * scale, -norm * scale],
            ),
            Pass::Band => {
                // Split the band-pass gain 1/Q between drive and pickup.
                // With sqrt(Q) makeup gain the pickup then stays bounded
                // even if Q drops while the filter is ringing.
                let level = resonance.sqrt();
                drive = drive.map(|x| x / level);
                let pickup = norm * scale / level;
                (coupling / resonance, [pickup, -g * pickup])
            }
        };
        Self {
            // The two integrators advance by twice the midpoint step.
            // Fold those operations into the coefficients once per block.
            band: 2.0 * norm - 1.0,
            coupling: 2.0 * coupling,
            low: 1.0 - 2.0 * low,
            drive,
            direct,
            mix,
        }
    }

    #[inline]
    fn combine(self, target: Self, between: impl Fn(f64, f64) -> f64) -> Self {
        Self {
            band: between(self.band, target.band),
            coupling: between(self.coupling, target.coupling),
            low: between(self.low, target.low),
            direct: between(self.direct, target.direct),
            drive: std::array::from_fn(|i| between(self.drive[i], target.drive[i])),
            mix: std::array::from_fn(|i| between(self.mix[i], target.mix[i])),
        }
    }

    // Each endpoint contracts the two integrators on silence. Interpolate
    // their transitions in the same units to retain that property.
    #[inline]
    fn interpolate(self, delta: Self, ramp: Ramp) -> Self {
        self.combine(delta, |end, change| ramp.at_delta(end, change))
    }
}

#[derive(Debug, Default)]
pub(crate) struct Stereo {
    band: [f64; 2],
    low: [f64; 2],
}

impl Stereo {
    pub(crate) fn attenuate(&mut self, factor: f64) {
        debug_assert!((0.0..=1.0).contains(&factor));
        self.band = self.band.map(|x| x * factor);
        self.low = self.low.map(|x| x * factor);
    }

    #[inline]
    pub(crate) fn filter(&mut self, input: [f64; 2], t: Tuning) -> [f64; 2] {
        std::array::from_fn(|i| {
            let band = self.band[i];
            let low = self.low[i];
            self.band[i] = t.band * band - t.coupling * low + t.drive[0] * input[i];
            self.low[i] = t.coupling * band + t.low * low + t.drive[1] * input[i];
            t.mix[0] * band + t.mix[1] * low + t.direct * input[i]
        })
    }

    pub(crate) fn settle(&mut self) {
        for i in 0..2 {
            crate::biquad::settle_pair(&mut self.band[i], &mut self.low[i]);
        }
    }

    #[inline]
    pub(crate) fn bound<const LIMIT: u16>(&mut self) {
        for i in 0..2 {
            bound_pair::<LIMIT>(&mut self.band[i], &mut self.low[i]);
        }
    }
}

/// Stereo band-pass with unity gain at its center frequency. The state
/// uses the same units across changes in cutoff and resonance.
#[derive(Debug, Default)]
pub struct Resonator {
    state: Stereo,
    tuning: Tuning,
}

impl Resonator {
    /// Set the center in cycles per sample (0 to 0.5 exclusive) and positive Q.
    pub fn tune(&mut self, frequency: f64, q: f64) {
        let g = (std::f64::consts::PI * frequency).tan();
        self.tuning = Tuning::from_warped(g, q, Pass::Band);
    }

    #[inline]
    pub fn filter(&mut self, input: [f64; 2]) -> [f64; 2] {
        let output = self.state.filter(input, self.tuning);
        self.state.bound::<64>();
        output
    }
}

/// All stages use the same cutoff and ramp, but may sit at different
/// positions in the signal chain.
#[derive(Debug)]
pub(crate) struct Bank<const N: usize> {
    pub(crate) stages: [Stereo; N],
    delta: Option<[Tuning; N]>,
    end: [Tuning; N],
    initialized: bool,
}

impl<const N: usize> Default for Bank<N> {
    fn default() -> Self {
        Self {
            stages: std::array::from_fn(|_| Stereo::default()),
            delta: None,
            end: [Tuning::default(); N],
            initialized: false,
        }
    }
}

impl<const N: usize> Bank<N> {
    /// A partial ramp can leave the stages at intermediate settings.
    /// Only an unramped bank can reuse its target on the next edit.
    pub(crate) fn holds_target(&self) -> bool {
        self.initialized && self.delta.is_none()
    }

    pub(crate) fn tune(&mut self, cutoff: f64, q: [f64; N], pass: Pass) {
        self.retune::<true>(cutoff, q, pass);
    }

    #[inline]
    pub(crate) fn retune<const RAMP: bool>(&mut self, cutoff: f64, q: [f64; N], pass: Pass) {
        let g = (std::f64::consts::PI * cutoff).tan();
        let target = q.map(|q| Tuning::from_warped(g, q, pass));
        self.delta = (RAMP && self.initialized && target != self.end)
            .then(|| std::array::from_fn(|i| self.end[i].combine(target[i], |a, b| a - b)));
        self.end = target;
        self.initialized = true;
    }

    /// Keep the steady path free of per-stage ramp checks.
    #[inline]
    pub(crate) fn cascade(&mut self, mut frame: [f64; 2], ramp: Ramp) -> [f64; 2] {
        if let Some(delta) = &self.delta {
            for ((stage, &change), to) in self.stages.iter_mut().zip(delta).zip(&mut self.end) {
                let tuning = to.interpolate(change, ramp);
                if ramp.partial_end {
                    *to = tuning;
                }
                frame = stage.filter(frame, tuning);
            }
        } else {
            for (stage, &tuning) in self.stages.iter_mut().zip(&self.end) {
                frame = stage.filter(frame, tuning);
            }
        }
        frame
    }

    #[inline]
    pub(crate) fn filter(&mut self, index: usize, frame: [f64; 2], ramp: Ramp) -> [f64; 2] {
        let mut tuning = self.end[index];
        if let Some(delta) = &self.delta {
            tuning = tuning.interpolate(delta[index], ramp);
            if ramp.partial_end {
                self.end[index] = tuning;
            }
        }
        self.stages[index].filter(frame, tuning)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        filters::{Bandpass, Coefficients, Highpass, Lowpass, Section},
        ramp,
    };

    #[test]
    fn a_muted_buss_filter_settles_with_the_other_channel_active() {
        let mut state = super::Stereo::default();
        let t = super::Tuning::from_warped(
            (std::f64::consts::PI * 350. / 44_100.).tan(),
            0.51764,
            super::Pass::High,
        );
        state.filter([0.125; 2], t);
        for _ in 0..32 {
            for _ in 0..1024 {
                state.filter([0., 0.125], t);
                state.bound::<16>();
            }
            state.settle();
        }
        assert_eq!([state.band[0], state.low[0]], [0., 0.]);
        assert!(state.low[1].abs() > 0.01);
    }

    #[test]
    fn constant_tunings_reproduce_the_direct_sections() {
        for pass in [Pass::Low, Pass::High, Pass::Band] {
            for (cutoff, q) in [
                (10. / 192000., 1.93185165),
                (0.4, 0.2),
                (0.0001, 0.0825),
                (0.42, 8.33),
                (0.4999, 4.46570214),
            ] {
                let mut bank = Bank::<1>::default();
                let mut direct = Section::default();
                let expected = match pass {
                    Pass::Low => Coefficients::tune::<Lowpass>(cutoff, q),
                    Pass::High => Coefficients::tune::<Highpass>(cutoff, q),
                    Pass::Band => Coefficients::tune::<Bandpass>(cutoff, q),
                };
                for len in [1, 513, 127, 4096] {
                    bank.tune(cutoff, [q], pass);
                    assert!(bank.delta.is_none());
                    for (i, (_, ramp)) in ramp::mono_frames(&mut vec![0.; len]).enumerate() {
                        let input = [if i == 0 { 1. } else { 0. }, (i as f64 * 0.35).cos()];
                        let result = bank.filter(0, input, ramp);
                        for (actual, reference) in
                            result.into_iter().zip(direct.filter(input, expected))
                        {
                            assert!(
                                (actual - reference).abs() < 1e-8,
                                "{pass:?} {cutoff} {i}: {actual} vs {reference}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn retuning_cannot_increase_energy_on_silence() {
        let energy = |s: &Stereo, i: usize| s.band[i] * s.band[i] + s.low[i] * s.low[i];
        for pass in [Pass::Low, Pass::High, Pass::Band] {
            for angle in 0..64 {
                let (a, b) = (f64::from(angle) * 0.1).sin_cos();
                let mut bank = Bank::<1>::default();
                bank.stages[0] = Stereo {
                    band: [a, b],
                    low: [b, -a],
                };
                bank.tune(0.00005, [0.2], pass);
                for (cutoff, q, frames) in [
                    (0.4999, 8.93, 1),
                    (0.00025, 0.5, 127),
                    (0.495, 1.93, 19),
                    (0.00005, 0.2, 2),
                ] {
                    bank.tune(cutoff, [q], pass);
                    assert!(bank.delta.is_some());
                    for (_, ramp) in ramp::mono_frames(&mut vec![0.; frames]) {
                        let before = [0, 1].map(|i| energy(&bank.stages[0], i));
                        bank.filter(0, [0.; 2], ramp);
                        for (i, bound) in before.into_iter().enumerate() {
                            assert!(energy(&bank.stages[0], i) <= bound * (1.0 + 1e-14));
                        }
                    }
                }
            }
        }
    }
}
