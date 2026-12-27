//! Pop3 and ConsoleX share the compressor and gate. StoneFireComp
//! uses the same compressor on each side of its crossover.

use super::{Dynamics, peak};
use crate::noise;
use std::f64::consts::FRAC_PI_2;

// Values below the input guard threshold are not reliable detector
// signals. Keep the requested threshold for the actual gain calculation.
const GUARD_LIMIT: f64 = noise::DENORMAL_THRESHOLD.next_down();

#[inline]
fn clear_subnormal(value: f64) -> f64 {
    if value < f64::MIN_POSITIVE {
        0.0
    } else {
        value
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Compression {
    threshold: f64,
    trigger: f64,
    ratio: f64,
    attack: f64,
    release: f64,
}

fn mix_ratio(value: f64) -> f64 {
    1. - (1. - value).powf(2.)
}

fn gate_threshold(value: f64) -> f64 {
    // At zero, retain the original response to any nonzero input.
    if value == 0. {
        0.
    } else {
        value.powf(4.).max(GUARD_LIMIT)
    }
}

impl Compression {
    pub fn new([threshold, ratio, attack, release]: [f64; 4], scale: f64) -> Self {
        let threshold = threshold.powf(4.0);
        Self {
            threshold,
            trigger: threshold.max(GUARD_LIMIT),
            ratio: mix_ratio(ratio),
            attack: 1.0 / ((attack.powf(3.0) * 5000.0 + 500.0) * scale),
            release: 1.0 / ((release.powf(5.0) * 50000.0 + 500.0) * scale),
        }
    }
}

#[derive(Debug)]
pub struct Compressor([f64; 2]);

impl Default for Compressor {
    fn default() -> Self {
        Self([1.0; 2])
    }
}

impl Compressor {
    // Pull the higher gain toward its partner by at most one attack
    // step. Crossing the lower gain makes the channels keep reducing
    // each other even when both inputs are below threshold.
    #[inline]
    fn link(&mut self, attack: f64) {
        let lower = self.0[0].min(self.0[1]);
        self.0 = self.0.map(|gain| (gain - gain * attack).max(lower));
    }

    /// Apply the band trim to the compressed signal. The parallel dry
    /// path follows cuts but receives no gain boost.
    #[inline]
    pub fn process<const N: usize>(
        &mut self,
        band: [f64; N],
        settings: &Compression,
        trim: f64,
    ) -> [f64; N] {
        let gain = self.gains(band, settings, trim);
        std::array::from_fn(|ch| band[ch] * gain[ch])
    }

    /// Use the detector without passing a full-band signal through
    /// the same sample-rate converter as the sidechain.
    #[inline]
    pub fn gains<const N: usize>(
        &mut self,
        band: [f64; N],
        settings: &Compression,
        trim: f64,
    ) -> [f64; N] {
        const { assert!(N == 1 || N == 2) }
        for (gain, level) in self.0.iter_mut().zip(band.map(f64::abs)) {
            if level > settings.trigger {
                *gain -= *gain * settings.attack;
                *gain += settings.threshold / level * settings.attack;
            } else {
                *gain = *gain * (1.0 - settings.release) + settings.release;
            }
        }
        if N == 2 {
            self.link(settings.attack);
        }
        let dry = (1.0 - settings.ratio) * trim.min(1.0);
        std::array::from_fn(|ch| {
            let gain = &mut self.0[ch];
            *gain = clear_subnormal(gain.min(1.0));
            dry + *gain * settings.ratio * trim
        })
    }
}

#[derive(Debug, Default)]
pub struct Pop {
    poles: [super::Pole; 3],
    band: Band,
}

// ConsoleX already prepares both bands together. Its history only needs
// the compressor and gate, without Pop3’s per-control timing cache.
#[derive(Debug)]
pub(crate) struct Band {
    compressor: Compressor,
    gate: f64,
}

impl Default for Band {
    fn default() -> Self {
        Self {
            compressor: Default::default(),
            gate: 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Settings {
    compressor: Compression,
    gate_threshold: f64,
    gate_ratio: f64,
    sustain: f64,
    gate_release: f64,
}

impl Settings {
    /// Nominal attack, release and gate release times of a ConsoleX band.
    /// These are the reciprocal coefficients in milliseconds.
    #[cfg(feature = "meters")]
    pub fn console_periods_ms(attack: f64, release: f64, gate_release: f64) -> [f64; 3] {
        let rate = 96_000.;
        let settings = Self::new(
            [0., 0., attack, release],
            [0., 0., 0., gate_release],
            crate::math::scale(rate),
        );
        [
            settings.compressor.attack,
            settings.compressor.release,
            settings.gate_release,
        ]
        .map(|step| 1000. / (rate * step))
    }

    pub(crate) fn new(compressor: [f64; 4], gate: [f64; 4], scale: f64) -> Self {
        let [threshold, ratio, sustain, release] = gate;
        Self {
            compressor: Compression::new(compressor, scale),
            gate_threshold: gate_threshold(threshold),
            gate_ratio: mix_ratio(ratio),
            sustain: FRAC_PI_2 * (sustain + 1.0).powf(4.0),
            gate_release: 1.0 / ((release.powf(5.0) * 500000.0 + 500.0) * scale),
        }
    }
}

impl Band {
    #[cfg(feature = "meters")]
    pub(crate) fn minimum_gain(&self) -> f64 {
        let [l, r] = self.compressor.0;
        l.min(r)
    }

    // The gate listens before compression. ConsoleX also uses this
    // gain on the uncompressed EQ sends and Air band.
    #[inline]
    pub(crate) fn process_band<const N: usize>(
        &mut self,
        band: &mut [f64; N],
        trim: f64,
        settings: &Settings,
    ) -> f64 {
        let gate_input = peak(*band);
        *band = self.compressor.process(*band, &settings.compressor, trim);
        if gate_input > settings.gate_threshold {
            self.gate = settings.sustain;
        } else {
            self.gate = clear_subnormal(self.gate * (1.0 - settings.gate_release));
        }
        if self.gate < FRAC_PI_2 {
            1.0 - settings.gate_ratio + self.gate.sin() * settings.gate_ratio
        } else {
            1.0
        }
    }
}

impl Dynamics<8> for Pop {
    type Settings = Settings;

    // Keep the input guard below the detector floor, even at low thresholds.
    const HIGH_GAIN: bool = true;

    fn prepare<const N: usize>(&mut self, sample_rate: f64, params: &[f32; 8]) -> Settings {
        let [
            threshold,
            ratio,
            attack,
            release,
            gate,
            gate_ratio,
            sustain,
            gate_release,
        ] = params.map(f64::from);
        let mut settings = Settings::new(
            [threshold, ratio, attack, release],
            [gate, gate_ratio, sustain, gate_release],
            1.,
        );
        let scale = crate::math::scale(sample_rate);
        for (pole, weight) in self.poles.iter_mut().zip([
            &mut settings.compressor.attack,
            &mut settings.compressor.release,
            &mut settings.gate_release,
        ]) {
            *weight = pole.at(*weight, scale);
        }
        settings
    }

    fn edit<const N: usize>(
        &mut self,
        rate: f64,
        old: &[f32; 8],
        p: &[f32; 8],
        s: &mut Self::Settings,
    ) {
        if old[2..4] != p[2..4] || old[6..] != p[6..] {
            *s = self.prepare::<N>(rate, p);
            return;
        }
        // Threshold and ratio edits leave the cached timing poles alone.
        let threshold = f64::from(p[0]).powf(4.);
        s.compressor.threshold = threshold;
        s.compressor.trigger = threshold.max(GUARD_LIMIT);
        s.compressor.ratio = mix_ratio(f64::from(p[1]));
        s.gate_threshold = gate_threshold(f64::from(p[4]));
        s.gate_ratio = mix_ratio(f64::from(p[5]));
    }
    #[inline(always)]
    fn process<const N: usize>(&mut self, mut dry: [f64; N], settings: &Settings) -> [f64; N] {
        let gate = self.band.process_band(&mut dry, 1., settings);
        dry.map(|sample| sample * gate)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rate_or_time_change_replaces_each_cached_pole_at_once() {
        let mut pop = Pop::default();
        let mut params = [0.25; 8];
        for rate in [44100., 96000., 192000., 44100.] {
            for index in [0, 2, 3, 7, 1] {
                params[index] = 1. - params[index];
                let actual = pop.prepare::<2>(rate, &params);
                let expected = Pop::default().prepare::<2>(rate, &params);
                assert_eq!(actual.compressor.attack, expected.compressor.attack);
                assert_eq!(actual.compressor.release, expected.compressor.release);
                assert_eq!(actual.gate_release, expected.gate_release);
            }
        }
    }

    #[test]
    fn the_input_guard_cannot_open_a_gate_or_start_compression() {
        let mut pop = Pop::default();
        let settings = Settings::new([0., 1., 0., 1.], [1e-8, 1., 0., 0.], 1.);
        let guard = noise::high_gain_denormal(0., u32::MAX);
        for _ in 0..8192 {
            pop.process([guard; 2], &settings);
        }
        assert_eq!(pop.band.compressor.0, [1.; 2]);
        assert!(pop.band.gate < 1e-6);
        pop.process([noise::DENORMAL_THRESHOLD; 2], &settings);
        assert!(pop.band.compressor.0[0] < 1.);
        assert_eq!(pop.band.gate, settings.sustain);
        let disabled = Settings::new([1.; 4], [0., 1., 0., 0.], 1.);
        assert_eq!(pop.band.process_band(&mut [guard; 2], 1., &disabled), 1.);
    }

    #[test]
    fn both_envelopes_finish_decaying_before_they_stall() {
        let mut pop = Pop::default();
        let settings = Settings::new([0., 1., 0., 1.], [1., 1., 0., 0.], 1.);
        for _ in 0..400_000 {
            pop.process([0.125, -0.25], &settings);
        }
        assert_eq!(pop.band.compressor.0, [0.; 2]);
        assert_eq!(pop.band.gate, 0.);
        let gain = pop.band.process_band(&mut [2., 1.], 1., &settings);
        assert_eq!(gain, 1.);
        pop.process([0., 0.], &settings);
        assert_eq!(pop.band.compressor.0, [settings.compressor.release; 2]);
    }

    #[test]
    fn the_stereo_link_stops_at_the_other_gain() {
        for (low, expected) in [(0.9, 0.9), (0.5, 0.75), (1., 1.)] {
            let mut left = Compressor([1., low]);
            let mut right = Compressor([low, 1.]);
            left.link(0.25);
            right.link(0.25);
            assert_eq!(left.0, [expected, low]);
            assert_eq!(right.0, [low, expected]);
        }
    }

    #[test]
    fn a_threshold_crossing_cannot_start_an_attack_during_release() {
        for scale in [1., crate::math::scale(192_000.)] {
            let settings = Compression::new([0.5, 1., 0., 1.], scale);
            let above = f64::from(0.0625_f32.next_up());
            let mut a = Compressor::default();
            let mut b = Compressor::default();
            a.process([above, 0.03125], &settings, 1.);
            b.process([0.03125, above], &settings, 1.);
            assert!(a.0[0] < 1. && a.0[0] > 0.999999);
            assert_eq!(a.0[0], a.0[1]);
            let mut previous = a.0[0];
            for _ in 0..4096 {
                a.process([0.03125, -0.03125], &settings, 1.);
                b.process([-0.03125, 0.03125], &settings, 1.);
                assert_eq!(a.0, b.0);
                assert!(a.0[0] >= previous && a.0[0] <= 1.);
                previous = a.0[0];
            }
        }
    }

    #[test]
    fn the_mono_detector_never_pulls_toward_a_second_channel() {
        let settings = Compression::new([0.5, 1., 0., 1.], 1.);
        let mut processor = Compressor([1., 0.]);
        assert_eq!(processor.process([0.03125], &settings, 1.), [0.03125]);
        let [sample] = processor.process([-0.5], &settings, 1.);
        let expected = 1.0 - settings.attack + (settings.threshold / 0.5) * settings.attack;
        assert_eq!(sample, -0.5 * expected);
    }
}
