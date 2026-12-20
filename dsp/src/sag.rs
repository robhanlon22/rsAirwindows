//! Leaky level detectors for dynamic cabinet responses and supply sag.

use crate::delay::History;

/// The power supply and cabinet processors add the newest magnitude, remove
/// the one a window ago, then discharge by a fixed amount. Read the retiring
/// value before overwriting its slot so the full window is usable.
#[derive(Debug, Clone)]
pub struct Envelope<const N: usize> {
    levels: [f64; N],
    cursor: usize,
    value: f64,
}

impl<const N: usize> Default for Envelope<N> {
    fn default() -> Self {
        const { assert!(N > 0) }
        Self {
            levels: [0.; N],
            cursor: 0,
            value: 0.,
        }
    }
}

impl<const N: usize> Envelope<N> {
    #[inline]
    fn advance(&mut self) {
        self.cursor = self.cursor.checked_sub(1).unwrap_or(N - 1);
    }

    #[inline]
    fn demand(&mut self, magnitude: f64, window: usize, leak: f64) -> f64 {
        let window = window.clamp(1, N);
        let retired = self.levels[(self.cursor + window) % N];
        self.levels[self.cursor] = magnitude;
        self.advance();
        let divisor = window as f64;
        self.value + magnitude / divisor - retired / divisor - leak
    }

    /// Rebalance a cabinet's history before the first sample at a new
    /// window length. The old level already includes any discharge, so
    /// adjust only by the difference in means. Apply the bounds and
    /// the next discharge once, together with the incoming sample.
    pub fn resize(&mut self, previous: usize, next: usize) {
        if previous == 0 {
            return;
        }
        let mean = |len: usize| {
            let len = len.clamp(1, N);
            let mut sum = 0.;
            // The next write position immediately precedes the latest sample.
            for age in 1..=len {
                sum += self.levels[(self.cursor + age) % N];
            }
            sum / len as f64
        };
        self.value += mean(next) - mean(previous);
    }

    /// Return the bounded envelope for one cabinet response.
    #[inline]
    pub fn response(&mut self, sample: f64, window: usize, leak: f64, limit: f64) -> f64 {
        self.value = self.demand(sample.abs(), window, leak).clamp(0., limit);
        self.value
    }

    /// Interpolate the two adjacent window means while retaining one
    /// leaky detector. As for [Self::response], call [Self::resize] when
    /// the integer part changes. Store the charge relative to that lower
    /// window so the next change in fraction cannot accumulate an offset.
    pub fn response_at(&mut self, sample: f64, window: f64, leak: f64, limit: f64) -> f64 {
        let window = window.clamp(1., N as f64);
        let length = window as usize;
        let mix = window - length as f64;
        if mix == 0. {
            return self.response(sample, length, leak, limit);
        }
        let mut sum = sample.abs();
        for age in 1..length {
            sum += self.levels[(self.cursor + age) % N];
        }
        let oldest = self.levels[(self.cursor + length) % N];
        let adjustment = mix * (oldest - sum / length as f64) / (length + 1) as f64;
        let demand = self.demand(sample.abs(), length, leak);
        let value = (demand + adjustment).clamp(0., limit);
        self.value = value - adjustment;
        value
    }

    /// A bypassed stage draws no current. Retire the old sample on
    /// schedule, including the discharge it would have had on silence.
    #[inline]
    pub fn skip(&mut self, delay: usize) {
        self.value = self.demand(0., delay, 1e-6).clamp(0., 1.);
    }

    /// Apply Logical4's signed demand. The excess above the ceiling
    /// attenuates this sample, but only the bounded level carries over.
    #[inline]
    pub fn saturate(&mut self, x: f64, delay: usize, intensity: f64) -> f64 {
        let demand = self.demand(x.abs() * intensity, delay, 1e-6);
        saturate(x, demand, &mut self.value)
    }
}

const CAPACITY: usize = 4096;
const GROUP: usize = 64;

/// PowerSag and Desk4 use up to 3,901 and 4,092 frames respectively.
pub type VariableSupply = StereoSupply<CAPACITY, { CAPACITY / GROUP }>;

/// Both channels use the same window length but track separate levels.
/// For a long window, cache the sums of complete groups. TransDesk
/// needs only eight frames, so it stores no group sums.
/// For N above 64, use a multiple of 64 and specify N / 64 groups.
#[derive(Debug)]
pub struct StereoSupply<const N: usize, const GROUPS: usize = 0> {
    history: History<[f64; 2], N>,
    levels: [f64; 2],
    window: usize,
    sums: [[f64; 2]; GROUPS],
    clock: crate::resample::WetClock,
    rate: f64,
    gain: [f64; 2],
}

impl<const N: usize, const GROUPS: usize> Default for StereoSupply<N, GROUPS> {
    fn default() -> Self {
        const { assert!(N <= GROUP && GROUPS == 0 || N == GROUPS * GROUP) }
        Self {
            history: History::default(),
            levels: [0.; 2],
            window: 0,
            sums: [[0.; 2]; GROUPS],
            clock: Default::default(),
            rate: 0.,
            gain: [1.; 2],
        }
    }
}

impl<const N: usize, const GROUPS: usize> StereoSupply<N, GROUPS> {
    pub fn reset(&mut self) {
        self.history.reset();
        self.levels = [0.; 2];
        self.window = 0;
        self.sums.fill([0.; 2]);
        self.clock = Default::default();
        self.rate = 0.;
        self.gain = [1.; 2];
    }

    /// Preserve the accumulated discharge relative to the old mean.
    /// Only the most recent next-1 frames stay in the new window. Adding an
    /// expired overload and then subtracting it could round away the newest sample.
    fn resize(&mut self, next: usize) {
        let previous = std::mem::replace(&mut self.window, next);
        if previous == 0 {
            return;
        }
        let old = self.sum(previous);
        let kept = self.sum(next - 1);
        for ch in 0..2 {
            self.levels[ch] += kept[ch] / next as f64 - old[ch] / previous as f64;
        }
    }

    fn sum(&self, frames: usize) -> [f64; 2] {
        // The older slice ends at the write head, so its length is
        // the newest sample's index. Writes run from high to low.
        // The newest group may be partial. Scan the oldest partial
        // group directly, since its total can include expired frames.
        let pos = self.history.as_slices().1.len();
        let mut start = 0;
        let mut sum = [0.; 2];
        let part = GROUP - pos % GROUP;
        if GROUPS != 0 && frames >= part {
            let newest = pos / GROUP;
            sum = self.sums[newest];
            start = part;
            let mut i = newest;
            while start + GROUP <= frames {
                i = if i + 1 == GROUPS { 0 } else { i + 1 };
                sum[0] += self.sums[i][0];
                sum[1] += self.sums[i][1];
                start += GROUP;
            }
        }
        for i in start..frames {
            let frame = self.history.at(i);
            sum[0] += frame[0];
            sum[1] += frame[1];
        }
        sum
    }

    #[inline]
    pub fn apply(&mut self, frame: [f64; 2], window: usize, intensity: f64) -> [f64; 2] {
        self.apply_at(frame, window, intensity, 44100.)
    }

    /// Integrate rectified demand in 44.1 kHz periods. Leave the signal
    /// path and the instantaneous color transfer at full host bandwidth.
    #[inline]
    pub fn apply_at(
        &mut self,
        frame: [f64; 2],
        window: usize,
        intensity: f64,
        rate: f64,
    ) -> [f64; 2] {
        if rate != self.rate {
            // A partial integration interval from the former grid must
            // not advance a later attack. Keep completed charge samples.
            self.clock = Default::default();
            self.rate = rate;
        }
        let demand = frame.map(|x| x.abs() * intensity);
        if let Some(incoming) = self.clock.input(demand, rate) {
            self.advance(incoming, window);
        }
        std::array::from_fn(|i| color(frame[i], (1. - self.levels[i]) * 2. - 1.) * self.gain[i])
    }

    fn advance(&mut self, incoming: [f64; 2], window: usize) {
        let window = window.clamp(1, N);
        let retired = if self.window == window {
            self.history.at(window - 1)
        } else {
            self.resize(window);
            [0.; 2]
        };
        self.history.push(incoming);
        if GROUPS != 0 {
            let pos = self.history.as_slices().1.len();
            // Start each group afresh. An overload in an older group must
            // eventually leave the detector even at maximum width.
            let sum = &mut self.sums[pos / GROUP];
            if pos % GROUP == GROUP - 1 {
                *sum = incoming;
            } else {
                sum[0] += incoming[0];
                sum[1] += incoming[1];
            }
        }
        let divisor = window as f64;
        self.gain = std::array::from_fn(|i| {
            let level = &mut self.levels[i];
            let demand = *level + incoming[i] / divisor - retired[i] / divisor - 1e-6;
            limit(demand, level)
        });
    }
}

#[inline]
fn limit(demand: f64, level: &mut f64) -> f64 {
    let gain = (1.0 - (demand - 1.0).max(0.)).max(0.5);
    *level = demand.clamp(0.0, 1.0);
    gain
}

#[inline]
fn saturate(x: f64, demand: f64, level: &mut f64) -> f64 {
    let gain = limit(demand, level);
    color(x, (1. - *level) * 2. - 1.) * gain
}

fn color(x: f64, thickness: f64) -> f64 {
    let level = x.abs().min(crate::clip::SINE_LIMIT);
    let bridge = if thickness > 0.0 {
        level.sin()
    } else {
        1.0 - level.cos()
    };
    let wet = thickness.abs();
    x * (1.0 - wet) + bridge.copysign(x) * wet
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_envelope<const N: usize>(window: usize, leak: f64, limit: f64) {
        let mut detector = Envelope::<N>::default();
        for i in 0..3 * N {
            let input = if i % N == 0 { -0.75 } else { 0. };
            let level = detector.response(input, window, leak, limit);
            let age = i % N;
            let expected = if age < window {
                (0.75 / window as f64 - leak * (age + 1) as f64).max(0.)
            } else {
                0.
            };
            assert!(
                (level - expected).abs() < 1e-12,
                "window {window} at {i} got {level}"
            );
        }
    }

    #[test]
    fn cabinet_envelopes_release_once_at_every_window_width() {
        for width in 4..=9 {
            check_envelope::<10>(width, 0.0001, 13.);
        }
        for width in 3..=36 {
            check_envelope::<44>(width, 1e-6, 100.);
        }
        check_envelope::<4>(4, 0., 1.);
    }

    #[test]
    fn cabinet_changes_preserve_discharge_and_retire_each_sample() {
        const N: usize = 44;
        let mut detector = Envelope::<N>::default();
        let mut previous = 0;
        let mut reference = [0.; N];
        let mut prior_mean = 0.;
        let mut expected = 0f64;
        for i in 0..32 * N {
            let width = [3, 34, 5, 44, 1, 9, 9, 4][i % 8];
            let input = if i % 123 < 73 {
                ((i * 13) % 31) as f64 / 32.
            } else {
                0.
            };
            if width != previous {
                detector.resize(previous, width);
                previous = width;
            }
            let level = detector.response(input, width, 1e-4, 0.4);
            // Independently compute successive means of the complete
            // input history, including passages longer than the buffer.
            reference.rotate_right(1);
            reference[0] = input;
            let mean = reference[..width].iter().sum::<f64>() / width as f64;
            expected = (expected + (mean - prior_mean) - 1e-4).clamp(0., 0.4);
            prior_mean = mean;
            assert!((level - expected).abs() < 1e-12, "frame {i}");
        }
    }

    #[test]
    fn a_fractional_window_retains_its_discharge_through_an_integer() {
        let mut envelope = Envelope::<10>::default();
        let mut history = [0.; 10];
        let mut previous = 0;
        let (mut expected, mut last_mean) = (0., 0.);
        for i in 0..512 {
            let width = [4., 4.75, 5., 8.5, 8.75, 9., 4.25, 4.][i % 8];
            let length = width as usize;
            if length != previous {
                envelope.resize(previous, length);
                previous = length;
            }
            let sample = if i % 71 < 50 {
                ((i * 13) % 31) as f64 / 32.
            } else {
                0.
            };
            history.rotate_right(1);
            history[0] = sample;
            let mean = |n: usize| history[..n].iter().sum::<f64>() / n as f64;
            let now = mean(length) + (mean(length + 1) - mean(length)) * (width - length as f64);
            expected = (expected + (now - last_mean) - 1e-4).clamp(0., 0.4);
            last_mean = now;
            let got = envelope.response_at(sample, width, 1e-4, 0.4);
            assert!(
                (got - expected).abs() < 1e-12,
                "at frame {i}: {got} versus {expected}"
            );
        }
    }

    #[test]
    fn stereo_supply_tracks_two_independent_detectors_through_wrap_and_reset() {
        const N: usize = 7;
        let mut stereo = StereoSupply::<N>::default();
        for window in 1..=N {
            stereo.reset();
            let mut mono: [Envelope<N>; 2] = Default::default();
            for i in 0..4 * N + 1 {
                let intensity = [0.1, 2.0, 0.0, 1.5, 4.0][i % 5];
                let frame = [
                    if i % N == 0 { 1.0 } else { -0.125 },
                    if i % 4 == 1 { -0.75 } else { 0.0 },
                ];
                let expected =
                    std::array::from_fn(|ch| mono[ch].saturate(frame[ch], window, intensity));
                assert_eq!(stereo.apply(frame, window, intensity), expected);
                assert_eq!(stereo.levels, mono.each_ref().map(|m| m.value));
            }
        }
    }

    #[test]
    fn inactive_stages_retire_each_sample_once() {
        let mut detector = Envelope::<8>::default();
        detector.saturate(0.75, 3, 1.);
        detector.skip(3);
        detector.skip(3);
        assert!((detector.value - (0.25 - 3e-6)).abs() < 1e-12);
        detector.skip(3);
        assert_eq!(detector.value, 0.);
        for _ in 0..7 {
            detector.skip(3);
        }
        detector.saturate(0.375, 3, 1.);
        assert!((detector.value - (0.125 - 1e-6)).abs() < 1e-12);
    }

    #[test]
    fn supply_sums_match_every_width_around_group_and_history_wraps() {
        let mut detector = VariableSupply::default();
        let mut history = Vec::new();
        for i in 1..=2 * CAPACITY + 1 {
            let input = [(i % 31) as f64 / 32., -((i % 11) as f64) / 16.];
            detector.apply(input, 3, 1.);
            history.push(input.map(f64::abs));
            if matches!(
                i,
                1 | 63 | 64 | 65 | 4095 | 4096 | 4097 | 8191 | 8192 | 8193
            ) {
                let mut sum = [0.; 2];
                for (age, sample) in history.iter().rev().take(CAPACITY).enumerate() {
                    sum[0] += sample[0];
                    sum[1] += sample[1];
                    assert_eq!(detector.sum(age + 1), sum, "frame {i} at age {age}");
                }
                assert_eq!(detector.sum(CAPACITY), sum);
            }
        }
        detector.reset();
        assert_eq!(detector.sum(CAPACITY), [0.; 2]);
        assert_eq!(detector.levels, [0.; 2]);
        assert_eq!(detector.window, 0);
    }

    #[test]
    fn supply_retuning_preserves_discharge_and_the_previous_input_weights() {
        check_retuning::<CAPACITY, { CAPACITY / GROUP }>(&[1, 1, 64, 65, 3901, 4092, 4092, 3, 63]);
        check_retuning::<7, 0>(&[1, 2, 3, 4, 5, 6, 7]);
        check_retuning::<8, 0>(&[3, 8, 3, 6, 8]);
        check_retuning::<2432, 38>(&[549, 2390, 1195, 549, 2390]);
    }

    fn check_retuning<const N: usize, const GROUPS: usize>(widths: &[usize]) {
        let mut detector = StereoSupply::<N, GROUPS>::default();
        let mut history = Vec::new();
        let mut level = [0f64; 2];
        let mut previous = [0.; 2];
        for i in 0..2 * N + 1 {
            let width = widths[i % widths.len()];
            let intensity = [0.125, 0., 1., 4., 0.75][i % 5];
            let input = [(i % 13) as f64 / 16., -((i % 3) as f64) / 4.];
            detector.apply(input, width, intensity);
            history.push(input.map(|x| x.abs() * intensity));
            let mut total = [0.; 2];
            for frame in history.iter().rev().take(width) {
                total[0] += frame[0];
                total[1] += frame[1];
            }
            for ch in 0..2 {
                let mean = total[ch] / width as f64;
                level[ch] = (level[ch] + (mean - previous[ch]) - 1e-6).clamp(0., 1.);
                previous[ch] = mean;
                assert!(
                    (detector.levels[ch] - level[ch]).abs() < 1e-12,
                    "frame {i}, channel {ch}"
                );
            }
        }
    }
}
