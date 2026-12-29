//! Zero-crossing gates and the frequency-selective Gatelope and Gatelinked.
use crate::{Kernel, Precision, math, noise, ramp};

/// Track a dry signal and apply the resulting hold to a processed sample.
/// Dynamics listens before compression. The guitar processors listen before
/// their equalizers. Both use the same retrigger threshold and release.
#[derive(Debug, Default)]
pub struct ZeroCrossing {
    negative: bool,
    crossing: f64,
    hold: f64,
}

impl ZeroCrossing {
    const RELEASE: f64 = 0.028331119964586;
    const CROSSING: f64 = 66.;

    /// CStrip starts with a 66-frame hold on a positive first sample.
    /// The other gates start with one frame until they detect a crossing.
    pub fn process_strip(&mut self, input: f64, threshold: f64) -> f64 {
        self.process_strip_at(input, threshold, 1.)
    }

    pub fn process_strip_at(&mut self, input: f64, threshold: f64, scale: f64) -> f64 {
        if input > 0. && self.crossing == 0. {
            self.crossing = Self::CROSSING;
        }
        self.track_at(input, threshold, scale);
        self.apply(input)
    }

    /// Age CStrip's hold over a quiet interval with its gate disabled.
    pub fn skip(&mut self, frames: usize) {
        self.skip_at(frames, 1.);
    }

    pub fn skip_at(&mut self, frames: usize, scale: f64) {
        if frames > 0 {
            self.hold = (self.hold - Self::RELEASE * frames as f64 / scale).max(0.);
            self.negative = false;
            self.crossing = Self::CROSSING;
        }
    }

    /// Update the hold from the input before processing this frame.
    pub fn track(&mut self, x: f64, threshold: f64) {
        self.track_at(x, threshold, 1.);
    }

    /// Keep both the length of a negative half-cycle and the release
    /// in 44.1 kHz frames. The first positive crossing loads exactly
    /// 66 of those frames, independent of host sampling frequency.
    pub fn track_at(&mut self, x: f64, threshold: f64, scale: f64) {
        let release = Self::RELEASE / scale;
        if x > 0.0 {
            if self.negative {
                self.crossing = Self::CROSSING;
            }
            self.negative = false;
        } else {
            self.crossing = (self.crossing + 1. / scale).min(220.);
            self.negative = true;
        }
        let level = x.abs();
        if level > threshold {
            let duration = self.crossing.max(1.);
            // During release, a fresh attack starts a full hold.
            // While open, only a stronger signal renews the hold.
            if self.hold < 1. || (level > threshold * 1.1 && self.hold < duration) {
                self.hold = duration;
            } else {
                self.hold = (self.hold - release).max(1.);
            }
        } else {
            self.hold = (self.hold - release).max(0.);
        }
    }

    /// Apply the current hold to a sample from the signal path.
    pub fn apply(&self, x: f64) -> f64 {
        let level = self.hold.min(1.0);
        if level == 0.0 {
            0.0
        } else if level == 1.0 {
            x
        } else {
            x * level + (1.0 - x.abs().cos()).copysign(x) * (1.0 - level)
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct Band {
    low: f64,
    high: f64,
}
impl Band {
    fn process(&mut self, x: f64, treble: f64, bass: f64) -> f64 {
        let low = if treble >= 1.0 {
            self.low = x;
            x
        } else {
            self.low = math::one_pole(self.low, x, treble);
            self.low
        };
        let high = if bass > 0.0 {
            self.high = math::one_pole(self.high, x, bass);
            self.high
        } else {
            self.high = 0.0;
            0.
        };
        if treble > bass { low - high } else { 0. }
    }
}

#[derive(Debug, Clone, Copy)]
struct Envelope {
    filters: [[Band; 2]; 9],
    treble: f64,
    bass: f64,
}

impl Default for Envelope {
    fn default() -> Self {
        Self {
            filters: Default::default(),
            treble: 1.,
            bass: 0.,
        }
    }
}

pub type Gatelope = Gate<false>;
pub type Linked = Gate<true>;
#[derive(Debug)]
pub struct Gate<const ALWAYS_DITHER: bool> {
    current: Envelope,
    release: Envelope,
    opening: f64,
    threshold: f64,
    returning: bool,
    triggered: bool,
    mix: ramp::Control,
    noise: noise::Stereo,
}
impl<const ALWAYS_DITHER: bool> Default for Gate<ALWAYS_DITHER> {
    fn default() -> Self {
        Self {
            current: Default::default(),
            release: Default::default(),
            opening: 1.,
            threshold: 0.,
            returning: false,
            triggered: false,
            mix: Default::default(),
            noise: Default::default(),
        }
    }
}
#[derive(Debug)]
struct Settings {
    threshold: f64,
    attack: f64,
    index: usize,
    fraction: f64,
    treble_decay: f64,
    bass_decay: f64,
    wet: f64,
}
impl Settings {
    fn new([threshold, treble, bass, attack, wet]: [f32; 5], rate: f64) -> Self {
        let scale = crate::math::scale(rate);
        // Alternating A/B filters read the state from two design frames
        // ago. Retain that interval including its comb response. The
        // longest age at 192 kHz is 8.71 samples.
        let period = (2. * scale).clamp(2., 9.);
        Self {
            index: period as usize - 1,
            fraction: period.fract(),
            threshold: f64::from(threshold).powf(2.0),
            attack: (f64::from(attack).powf(3.0) * 3.0 + 0.003) / scale,
            treble_decay: ((1.0 - f64::from(treble)).powf(2.0) / 4196.0 + 1.).powf(1. / scale),
            bass_decay: ((1.0 - f64::from(bass)).powf(2.0) / 8192.0 + 1.).powf(1. / scale),
            wet: f64::from(wet),
        }
    }
}
impl Envelope {
    fn tail_weight(&self, threshold_edit: bool) -> f64 {
        // The guard itself can fill both lanes at roughly 5e-8. Ease in
        // the overlap from 1e-6 to 2e-6 so an inaudible difference in
        // the previous tail cannot switch a full-scale attack.
        let peak = self
            .filters
            .iter()
            .flatten()
            .map(|band| {
                if threshold_edit {
                    // Lowering Threshold can expose a held signal even
                    // when the two filters have settled to the same DC.
                    band.low.abs().max(band.high.abs())
                } else {
                    // A new attack only has to overlap the audible
                    // difference between the outgoing filters.
                    (band.low - band.high).abs()
                }
            })
            .fold(0., f64::max);
        math::smoothstep(peak * 1e6 - 1.)
    }

    fn advance(&mut self, dry: [f64; 2], s: &Settings, trigger: Option<f64>) -> [f64; 2] {
        if let Some(peak) = trigger {
            let attack = (s.attack - peak * s.attack * 0.5).max(0.0);
            self.treble = (self.treble + attack).min(2.0);
            self.bass = (self.bass - attack - attack).max(0.0);
            self.filters = [dry.map(|low| Band { low, high: 0.0 }); 9];
        } else {
            self.treble = (self.treble - self.bass) / s.treble_decay + self.bass;
            self.bass = (self.bass - self.treble) / s.bass_decay + self.treble;
        }
        self.bass = self.bass.min(1.0);
        let mut delayed = self.filters[s.index];
        if s.fraction > 0. {
            let older = self.filters[s.index + 1];
            for (band, previous) in delayed.iter_mut().zip(older) {
                band.low += (previous.low - band.low) * s.fraction;
                band.high += (previous.high - band.high) * s.fraction;
            }
        }
        let out = std::array::from_fn(|ch| delayed[ch].process(dry[ch], self.treble, self.bass));
        self.filters.copy_within(..8, 1);
        self.filters[0] = delayed;
        out
    }
}
impl<const ALWAYS_DITHER: bool> Kernel<5> for Gate<ALWAYS_DITHER> {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let s = Settings::new(*params, rate);
        let precision = if ALWAYS_DITHER {
            Precision::Single
        } else {
            precision
        };
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let peak = math::peak(dry);
            let trigger = peak > s.threshold;
            // Resetting both interleaved lanes discards the entire bass
            // estimate on the trigger frame. Let the old passband finish
            // half a millisecond of release under the new attack. Brief
            // dips below threshold must not restart an unfinished fade.
            if trigger && !self.triggered && self.opening >= 1. {
                self.opening = 1. - self.current.tail_weight(peak <= self.threshold);
                if self.opening < 1. {
                    self.release = self.current;
                }
            }
            // The first attack must reach the output immediately. If an
            // edit closes the gate again during the attack, retrace the
            // fade into its live release. A natural drop in input level
            // still gets the full response to a short transient.
            if trigger {
                self.returning = false;
            } else if self.opening < 1. && peak > self.threshold {
                self.returning = true;
            }
            self.threshold = s.threshold;
            self.triggered = trigger;
            let mut gated = self.current.advance(dry, &s, trigger.then_some(peak));
            if self.opening < 1. {
                let step = 2000. / rate;
                self.opening = if self.returning {
                    (self.opening - step).max(0.)
                } else {
                    (self.opening + step).min(1.)
                };
                let tail = self.release.advance(dry, &s, None);
                gated = math::mix(tail, gated, self.opening);
                if self.opening == 0. {
                    self.current = self.release;
                    self.opening = 1.;
                }
            }
            let wet = math::mix(dry, gated, self.mix.at_rate(s.wet, rate));
            [*l, *r] = self.noise.output(wet, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ZeroCrossing;

    #[test]
    fn neighboring_noise_floors_do_not_switch_the_attack() {
        use crate::{Kernel, Precision};
        let onset = |floor| {
            let mut gate = super::Gatelope::default();
            let settings = [0.75, 0., 0., 1., 1.];
            for _ in 0..44 {
                gate.render(
                    Precision::Double,
                    44_100.,
                    &settings,
                    &mut [floor; 1024],
                    &mut [-floor; 1024],
                );
            }
            let mut l = [0.25];
            gate.render(
                Precision::Double,
                44_100.,
                &[0.25, 0., 0., 1., 1.],
                &mut l,
                &mut [-0.125],
            );
            l[0]
        };
        for floor in [1e-6_f32, 1.5e-6, 2e-6] {
            let x = onset(f64::from(floor));
            let y = onset(f64::from(floor.next_up()));
            assert!((x - y).abs() < 1e-6, "{x} {y}");
        }
    }

    #[test]
    fn fresh_attacks_open_fully_after_a_pause() {
        use crate::{Kernel, Precision};
        fn check<const DITHER: bool>() {
            for precision in [Precision::Single, Precision::Double] {
                let mut gate = super::Gate::<DITHER>::default();
                let settings = [0.25, 0., 0., 1., 1.];
                // Include a quiet offset that both filters have already
                // absorbed. It makes no sound at their difference output.
                for floor in [0., 0.001] {
                    for _ in 0..44 {
                        gate.render(
                            precision,
                            44_100.,
                            &settings,
                            &mut [floor; 1024],
                            &mut [-floor; 1024],
                        );
                    }
                    let mut l = [0.25; 8];
                    let mut r = [-0.03125; 8];
                    gate.render(precision, 44_100., &settings, &mut l, &mut r);
                    for (x, y) in l.into_iter().zip(r) {
                        assert!(
                            (x - 0.25).abs() < 1e-7 && (y + 0.03125).abs() < 1e-7,
                            "{x} {y}"
                        );
                    }
                }
            }
        }
        check::<false>();
        check::<true>();
    }

    #[test]
    fn a_quiet_tone_does_not_retrigger_the_gate_on_every_peak() {
        let mut gate = ZeroCrossing::default();
        let threshold = 0.125 / 3. + 0.00018;
        let mut jumps = 0;
        for i in 1..=8192 {
            let x = 0.044 * (std::f64::consts::TAU * 1000. * f64::from(i) / 44100.).sin();
            let before = gate.hold.min(1.);
            gate.track(x, threshold);
            if x.abs() > threshold {
                assert_eq!(gate.apply(x), x);
            }
            if gate.hold.min(1.) - before > 0.1 {
                jumps += 1;
            }
        }
        assert!(jumps < 12, "{jumps} gain jumps");
    }

    #[test]
    fn a_dip_during_release_cannot_mute_the_next_quiet_half_cycle() {
        let mut gate = ZeroCrossing::default();
        gate.track(-0.044, 0.042);
        gate.track(-0.042, 0.042);
        assert!(gate.hold < 1.);
        for _ in 0..78 {
            gate.track(-0.044, 0.042);
            assert_eq!(gate.apply(0.5), 0.5);
        }
        for _ in 0..80 {
            gate.track(-0.044, 0.042);
        }
        // Material below the opening level fades for the usual 36 frames.
        for _ in 0..35 {
            gate.track(-0.04, 0.042);
        }
        assert!(gate.apply(-0.04) < 0.);
        gate.track(-0.04, 0.042);
        assert_eq!(gate.apply(-0.04), 0.);
    }

    #[test]
    fn a_quiet_negative_attack_can_finish_without_rearming_the_hold() {
        let mut gate = ZeroCrossing::default();
        for _ in 0..220 {
            gate.track(-0.044, 0.042);
            assert_eq!(gate.apply(-0.044), -0.044);
        }
        // A stronger signal renews the full hold. Staying between the
        // two thresholds must let it decay again.
        assert_eq!(gate.hold, 1.);
        gate.track(-0.05, 0.042);
        assert_eq!(gate.hold, 220.);
        for _ in 0..8000 {
            gate.track(-0.044, 0.042);
        }
        assert_eq!(gate.hold, 1.);
        for _ in 0..40 {
            gate.track(0., 0.042);
        }
        assert_eq!(gate.apply(0.1), 0.);
    }

    #[test]
    fn quiet_positive_attack_stays_open_through_the_first_crossing() {
        let mut gate = ZeroCrossing::default();
        let threshold = 0.5_f64.powi(3) / 3.0 + 0.00018;
        for x in std::iter::repeat_n(0.044, 80).chain([-0.044]) {
            gate.track(x, threshold);
            assert_eq!(gate.apply(x), x);
        }
        for _ in 0..40 {
            gate.track(0.0, threshold);
        }
        assert_eq!(gate.apply(0.1), 0.0);
    }
}
