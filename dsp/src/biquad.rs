//! Direct form II transposed. Coefficients are shared by the two lanes, while
//! the two integrators belong to each channel and persist across host blocks.

use crate::filters::{Bandpass, Coefficients, Lowpass, Response};

// The original four filter types are one-based with a small offset
// before rounding up. Preserve the exact boundaries for host and DSP.
pub fn filter_type(x: f64) -> f64 {
    (x * 3.999 + 1e-05).ceil()
}

pub const FILTER_TYPES: crate::Menu =
    crate::Menu::with_selector(&["Lowpass", "Highpass", "Bandpass", "Notch"], |x, _| {
        filter_type(x) as usize - 1
    });

/// Reference readout at 44.1 kHz for clients using the original Hz scale.
pub fn classic_hz(frequency: f64) -> f64 {
    (frequency * 0.499).max(0.0001) * 44100.
}

pub fn cubic_hz(x: f64) -> f64 {
    classic_hz(x * x * x * 0.9999 + 0.0001)
}

/// Percentage of host Nyquist, including the floor that protects the
/// poles near DC. The two interleaved banks each run at half rate.
pub fn classic_percent(frequency: f64) -> f64 {
    200. * (frequency * 0.499).max(0.0001)
}

pub fn cubic_percent(x: f64) -> f64 {
    classic_percent(x * x * x * 0.9999 + 0.0001)
}

pub fn resonance(x: f64) -> f64 {
    x * x * x * 29.99 + 0.01
}

/// The two integrators of one channel of a transposed biquad.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct TransposedState {
    pub z1: f64,
    pub z2: f64,
}

// Leave exponent headroom for the next stage and its feedback gain.
const MIN_STATE: f64 = f64::MIN_POSITIVE * 65536.0;

impl TransposedState {
    /// Attenuate both delays together to preserve the filter phase.
    #[inline]
    pub(crate) fn decay(&mut self, gain: f64) {
        self.z1 = crate::noise::flush_tiny(self.z1 * gain);
        self.z2 = crate::noise::flush_tiny(self.z2 * gain);
    }

    #[inline]
    pub fn filter(&mut self, input: f64, coefficients: Coefficients) -> f64 {
        self.filter_with(input, coefficients, std::convert::identity)
    }

    /// Apply a nonlinear output stage before feeding back into both integrators.
    #[inline]
    pub fn filter_with(
        &mut self,
        input: f64,
        coefficients: Coefficients,
        shape: impl FnOnce(f64) -> f64,
    ) -> f64 {
        let [a0, a1, a2] = coefficients.feedforward;
        let [b1, b2] = coefficients.feedback;
        let output = shape(input * a0 + self.z1);
        self.z1 = input * a1 - output * b1 + self.z2;
        self.z2 = input * a2 - output * b2;
        output
    }

    /// The band-pass recurrence omits the zero middle tap, preserving signed zero.
    #[inline]
    pub fn bandpass(&mut self, input: f64, coefficients: Coefficients) -> f64 {
        let [a0, _, a2] = coefficients.feedforward;
        let [b1, b2] = coefficients.feedback;
        let output = input * a0 + self.z1;
        self.z1 = -(output * b1) + self.z2;
        self.z2 = input * a2 - output * b2;
        output
    }

    /// A regenerative path receives exact silence. Retire both residuals
    /// together before rounding can sustain a subnormal oscillation.
    #[inline]
    pub fn feedback_bandpass(&mut self, input: f64, coefficients: Coefficients) -> f64 {
        let output = self.bandpass(input, coefficients);
        self.settle();
        output
    }

    pub(crate) fn settle(&mut self) {
        settle_pair(&mut self.z1, &mut self.z2);
    }

    // In a band-pass the delay sum represents the low integrator.
    // The difference represents the band integrator. Move them together.
    pub(crate) fn retune_bandpass(&mut self, sum_ratio: f64, difference_ratio: f64) {
        let sum = (self.z1 + self.z2) * sum_ratio;
        let difference = (self.z1 - self.z2) * difference_ratio;
        self.z1 = (sum + difference) * 0.5;
        self.z2 = (sum - difference) * 0.5;
    }

    /// Switching coefficients can pump energy into a stable section. Scale both
    /// integrators together so ordinary signals and relative phase are unchanged.
    #[inline]
    pub fn bound<const LIMIT: u16>(&mut self) {
        bound_pair::<LIMIT>(&mut self.z1, &mut self.z2);
    }
}

// Retire both integrators together, never at a zero crossing.
#[inline]
pub(crate) fn settle_pair(first: &mut f64, second: &mut f64) {
    if first.abs().max(second.abs()) < MIN_STATE {
        *first = 0.;
        *second = 0.;
    }
}

#[inline]
pub(crate) fn bound_pair<const LIMIT: u16>(first: &mut f64, second: &mut f64) {
    let headroom = f64::from(LIMIT);
    if first.abs() > headroom || second.abs() > headroom {
        let gain = headroom / first.abs().max(second.abs());
        *first *= gain;
        *second *= gain;
    }
}

#[derive(Debug, Default, Clone)]
pub struct Stereo {
    coefficients: Coefficients,
    history: [TransposedState; 2],
}

impl Stereo {
    /// Release one channel without changing its tuning or the other channel.
    pub(crate) fn decay(&mut self, channel: usize, gain: f64) {
        self.history[channel].decay(gain);
    }

    /// Replace the complete response without disturbing either channel's history.
    pub fn tune<R: Response>(&mut self, frequency: f64, resonance: f64) {
        self.coefficients = Coefficients::tune::<R>(frequency, resonance);
    }

    pub fn tune_bandpass(&mut self, frequency: f64, resonance: f64) {
        self.tune::<Bandpass>(frequency, resonance);
    }

    /// Preserve the two physical integrators when only the center
    /// frequency of a band-pass changes. Q must remain constant.
    pub(crate) fn move_bandpass(&mut self, frequency: f64, resonance: f64) {
        let old = self.coefficients;
        self.tune_bandpass(frequency, resonance);
        if old.feedforward[0] > 0.0 && old.feedback != self.coefficients.feedback {
            // With g = tan(pi*f) the delay sum scales with a0 and the
            // difference with a0/g = norm/Q. Recover 4*norm from the
            // feedback coefficients without storing or recomputing g.
            let four_norm = |[b1, b2]: [f64; 2]| 1.0 - b1 + b2;
            let sum = self.coefficients.feedforward[0] / old.feedforward[0];
            let difference = four_norm(self.coefficients.feedback) / four_norm(old.feedback);
            for channel in &mut self.history {
                channel.retune_bandpass(sum, difference);
            }
        }
    }

    pub fn tune_lowpass(&mut self, frequency: f64, resonance: f64) {
        self.tune::<Lowpass>(frequency, resonance);
    }

    /// Carry a ringing section into the new response without increasing its tail energy.
    pub fn retune<R: Response>(&mut self, frequency: f64, resonance: f64) {
        let old = self.coefficients.feedback;
        self.tune::<R>(frequency, resonance);
        crate::filters::Feedback::transfer(old, self.coefficients.feedback, &mut self.history);
    }

    /// Switching between stable poles can amplify the stored energy.
    /// Bound each channel's pair together, only when the poles move so
    /// steady controls produce identical results at every block size.
    pub(crate) fn retune_lowpass<const LIMIT: u16, const MISMATCH: u16>(
        &mut self,
        frequency: f64,
        resonance: f64,
    ) {
        let previous = self.coefficients.feedback;
        self.tune_lowpass(frequency, resonance);
        if self.coefficients.feedback != previous {
            for state in &mut self.history {
                state.bound::<LIMIT>();
            }
            bound_retune::<MISMATCH, MISMATCH>(self.coefficients, &mut self.history);
        }
    }

    #[inline]
    pub fn left(&mut self, x: f64) -> f64 {
        self.history[0].filter(x, self.coefficients)
    }

    #[inline]
    pub fn right(&mut self, x: f64) -> f64 {
        self.history[1].filter(x, self.coefficients)
    }

    #[inline]
    pub fn frame(&mut self, [l, r]: [f64; 2]) -> [f64; 2] {
        [self.left(l), self.right(r)]
    }
}

/// The 25 kHz low-pass before the waveshapers in Shape and PurestWarm2.
/// Changing host block size must not restart its integrators.
#[derive(Debug, Default)]
pub struct Ultrasonic {
    cutoff: f64,
    section: Stereo,
}

impl Ultrasonic {
    #[expect(
        clippy::approx_constant,
        reason = "Preserve the original rounded Butterworth resonance"
    )]
    pub fn configure(&mut self, rate: f64) {
        let cutoff = (25_000.0 / rate).min(0.49);
        if self.cutoff != cutoff {
            self.cutoff = cutoff;
            self.section.retune::<Lowpass>(cutoff, 0.70710678);
        }
    }

    #[inline]
    pub fn process(&mut self, input: [f64; 2]) -> [f64; 2] {
        self.section.frame(input)
    }
}

/// Seven low-pass sections with a waveshaper between each pair in Dirt and Edge.
#[derive(Debug, Default)]
pub struct DriveBank {
    cutoff: f64,
    filters: [Stereo; 7],
}

impl DriveBank {
    /// Apply the history guard only when the poles change. Repeating it at
    /// every host block would make a sustained signal depend on block size.
    pub fn retune(&mut self, cutoff: f64) {
        if self.cutoff == cutoff {
            return;
        }
        self.cutoff = cutoff;
        for (filter, q) in self.filters.iter_mut().zip(crate::filters::limits::SEVEN) {
            for channel in &mut filter.history {
                channel.bound::<4>();
            }
            filter.retune::<Lowpass>(cutoff, q);
        }
        // Only the last section feeds the output directly.
        let stage = &mut self.filters[6];
        bound_retune::<4, 4>(stage.coefficients, &mut stage.history);
    }

    pub fn process(&mut self, input: [f64; 2], shape: impl Fn(f64) -> f64) -> [f64; 2] {
        let [first, following @ ..] = &mut self.filters;
        let mut frame = first.frame(input);
        for filter in following {
            frame = filter.frame(frame.map(&shape));
        }
        frame
    }
}

/// When the new poles approach DC or Nyquist, a mismatch between the
/// previous integrators can ring for hundreds of samples even if both are
/// small. Scale the pair together, only when coefficients change.
pub fn bound_retune<const LIMIT: u16, const TARGET: u16>(
    coefficients: Coefficients,
    channels: &mut [TransposedState; 2],
) {
    let [b1, b2] = coefficients.feedback;
    let pole_distance = (1.0 - b1.abs() + b2).sqrt();
    let headroom = f64::from(LIMIT) * pole_distance;
    for state in channels {
        let mismatch = (state.z1 - b1.signum() * state.z2).abs();
        if mismatch > headroom {
            let gain = f64::from(TARGET) * pole_distance / mismatch;
            state.z1 *= gain;
            state.z2 *= gain;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Coefficients, Stereo, TransposedState, bound_retune};

    #[test]
    fn a_moving_bandpass_preserves_both_integrators() {
        const Q: f64 = 0.6180339887498949;
        let decode = |filter: &Stereo, frequency: f64| {
            let g = (std::f64::consts::PI * frequency).tan();
            let gain = 2.0 * filter.coefficients.feedforward[0];
            filter
                .history
                .map(|s| [(s.z1 - s.z2) * g / gain, -(s.z1 + s.z2) / gain])
        };
        let mut filter = Stereo::default();
        let start = 200.0 / 44_100.0;
        filter.move_bandpass(start, Q);
        for _ in 0..32 {
            filter.left(0.25);
            filter.right(-0.125);
        }
        let original = decode(&filter, start);
        assert!(original.iter().flatten().all(|x| x.abs() > 0.01));
        for frequency in [25.0 / 192_000.0, 140.0 / 48_000.0, start] {
            filter.move_bandpass(frequency, Q);
            let after = decode(&filter, frequency);
            for (before, after) in original.iter().flatten().zip(after.iter().flatten()) {
                assert!((before - after).abs() < 1.0e-12);
            }
        }
    }

    #[test]
    fn changing_poles_bounds_only_the_overloaded_channel() {
        let mut filter = Stereo::default();
        filter.retune_lowpass::<8, 16>(0.2, 0.5);
        let loud = TransposedState { z1: 32.0, z2: -8.0 };
        let quiet = TransposedState {
            z1: -0.5,
            z2: 0.125,
        };
        filter.history = [loud, quiet];
        filter.retune_lowpass::<8, 16>(0.2, 0.5);
        assert_eq!(filter.history, [loud, quiet]);
        filter.retune_lowpass::<8, 16>(0.1, 0.5);
        assert_eq!(
            filter.history,
            [TransposedState { z1: 8.0, z2: -2.0 }, quiet]
        );
    }

    #[test]
    fn dropping_to_a_low_cutoff_limits_ringing_even_from_small_integrators() {
        let mut filter = Stereo::default();
        filter.retune_lowpass::<8, 16>(10_000.0 / 44_100.0, 0.5);
        filter.history[0].z2 = 1.0;
        filter.retune_lowpass::<8, 16>(100.0 / 44_100.0, 0.5);
        for _ in 0..128 {
            assert!(filter.left(0.0).abs() < 8.0);
        }
    }

    #[test]
    fn bounding_preserves_phase_and_leaves_quiet_integrators_untouched() {
        let mut state = TransposedState {
            z1: -16.0,
            z2: 64.0,
        };
        state.bound::<16>();
        assert_eq!([state.z1, state.z2], [-4.0, 16.0]);
        state.bound::<16>();
        assert_eq!([state.z1, state.z2], [-4.0, 16.0]);
    }

    #[test]
    fn a_muted_filter_retires_both_integrators_together() {
        let coefficients = Coefficients::tune::<crate::filters::Highpass>(350. / 44_100., 0.51764);
        let mut state = TransposedState::default();
        assert!(state.filter(0.125, coefficients) > 0.);
        for _ in 0..32 {
            for _ in 0..1024 {
                state.filter(0., coefficients);
                state.bound::<16>();
            }
            state.settle();
        }
        assert_eq!(state, TransposedState::default());
        state.z1 = f64::from_bits(1);
        state.z2 = super::MIN_STATE;
        let before = state;
        state.settle();
        assert_eq!(before, state);
        state.z2 = super::MIN_STATE.next_down();
        state.settle();
        assert_eq!(state, TransposedState::default());
    }

    #[test]
    fn retune_only_damps_the_channel_with_a_pole_mismatch() {
        let coefficients = Coefficients {
            feedforward: [0.0; 3],
            feedback: [1.0, 0.0625],
        };
        let mut channels = [
            TransposedState { z1: 8.0, z2: -8.0 },
            TransposedState { z1: 8.0, z2: 8.0 },
        ];
        bound_retune::<4, 2>(coefficients, &mut channels);
        assert_eq!(channels.map(|s| [s.z1, s.z2]), [[0.25, -0.25], [8.0, 8.0]]);
    }

    #[test]
    fn a_decaying_feedback_filter_finishes_at_zero() {
        let c = Coefficients::tune::<super::Bandpass>(0.0501, 0.26);
        let mut state = TransposedState::default();
        assert!(state.feedback_bandpass(0.25, c) > 0.);
        for _ in 0..16_384 {
            state.feedback_bandpass(0., c);
        }
        assert_eq!(state, TransposedState::default());

        // A zero crossing in just one delay is part of the response.
        let mut state = TransposedState { z1: 0., z2: 1e-40 };
        state.feedback_bandpass(0., c);
        assert_eq!(state.z1, 1e-40);
    }
}
