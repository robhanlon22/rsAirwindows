//! Rate conversion for processors with an independent design clock.
mod frame;
mod parallel;
pub use frame::FrameReturn;
pub(crate) use frame::{GraphClock, graph_delay};

mod wet;
pub(crate) use parallel::GainReturn;
pub use parallel::{
    Detector, Generator, Parallel, driven_latency, full_window_latency, latency, parallel_latency,
};
pub(crate) use wet::Routing;
pub use wet::{
    Balance, Blend, Calibrated, Direct, Divided, Driven, Linear, Lookahead, MinimumRate, Ramped,
    RampedSplit, Return, Serial, SteppedWet, Switched, Tapered, Wet, minimum_latency,
};

/// A parallel correction that adds to or subtracts from the original
/// signal at unity gain. Keep this branch at full host bandwidth.
#[derive(Debug, Default)]
pub struct Unity;

impl<const N: usize> Direct<N> for Unity {
    fn direct(input: [f64; 2], _controls: &[f32; N]) -> [f64; 2] {
        input
    }
}

/// Delay the converted branch to the first host frame on or after the
/// design lookahead. The phase offset is in host-frame × design-Hz units.
#[inline]
fn alignment<const HZ: usize, const FRAMES: usize>(rate: f64) -> (usize, f64) {
    align_delay::<HZ>(rate, FRAMES)
}

fn align_delay<const HZ: usize>(rate: f64, frames: usize) -> (usize, f64) {
    let span = frames as f64 * rate;
    let whole = (span / HZ as f64).ceil();
    (whole as usize, whole * HZ as f64 - span)
}

/// Delay for an additional design tick before host-clock mastering.
pub fn mastering_latency(rate: f64) -> u32 {
    full_window_latency(rate) + alignment::<44100, 1>(rate).0 as u32
}

/// Whole-frame latency for an aligned design-frame delay.
pub fn latency_with_lookahead<const HZ: usize, const FRAMES: usize>(rate: f64) -> u32 {
    latency::<HZ>(rate) + alignment::<HZ, FRAMES>(rate).0 as u32
}

/// Whole-frame compensation for the one-tick Lookahead processor.
pub fn aligned_latency<const HZ: usize>(rate: f64) -> u32 {
    latency_with_lookahead::<HZ, 1>(rate)
}

/// Fractional clock for a wet path tuned in samples at a specific rate.
/// Count Hz rather than adding a rounded fraction of a period. For instance
/// 160 frames at 48 kHz must always yield exactly 147 ticks at 44.1 kHz.
/// Accumulate the area of the input, including both sides of a boundary
/// frame, then interpolate successive returns. Leave dry audio at host rate.
#[derive(Debug, Default)]
pub struct WetClock {
    rate: f64,
    position: f64,
    sum: [f64; 2],
    returns: [[f64; 2]; 8],
}

impl WetClock {
    pub const BASE: f64 = 44_100.;

    /// How many network updates a block will perform. Only committed
    /// writes can retire an old tap. A block without a clock boundary
    /// must not retune filters or advance the delay history.
    pub fn ticks(&self, rate: f64, frames: usize) -> usize {
        if rate <= Self::BASE {
            return frames;
        }
        let mut start = self.position;
        if self.rate != 0. && self.rate != rate {
            start *= rate / self.rate;
        }
        if start.fract() == 0. && rate.fract() == 0. {
            return ((start + frames as f64 * Self::BASE) / rate) as usize;
        }
        // Follow the actual floating-point additions at unusual host
        // rates, including a partial frame preserved by a rate change.
        let mut count = 0;
        for _ in 0..frames {
            start += Self::BASE;
            if start >= rate {
                start -= rate;
                count += 1;
            }
        }
        count
    }

    #[inline]
    pub fn input(&mut self, input: [f64; 2], rate: f64) -> Option<[f64; 2]> {
        self.accumulate(input, rate, Self::BASE)
    }

    #[inline]
    pub fn accumulate(&mut self, input: [f64; 2], rate: f64, frequency: f64) -> Option<[f64; 2]> {
        if self.rate != rate {
            // Preserve fractional progress and input on a live rate change.
            if self.rate != 0. {
                self.position *= rate / self.rate;
            }
            self.rate = rate;
        }
        let step = frequency.min(rate);
        self.position += step;
        let carry = (self.position - rate).max(0.);
        let part = (step - carry) / rate;
        for (sum, x) in self.sum.iter_mut().zip(input) {
            *sum += x * part;
        }
        if self.position < rate {
            return None;
        }
        self.position = carry;
        Some(std::mem::replace(
            &mut self.sum,
            input.map(|x| x * (carry / rate)),
        ))
    }

    #[inline]
    pub fn push(&mut self, wet: [f64; 2]) {
        self.returns.copy_within(..7, 1);
        self.returns[0] = wet;
    }

    /// For a wet-only read from a delay of at least four samples, read
    /// ahead by this much to pay for the converter's group delay. Never
    /// advance the signal returned to the feedback path.
    pub fn lookahead(&self) -> usize {
        if self.rate <= Self::BASE { 0 } else { 4 }
    }

    /// Match the dry frame's clock. An integrated input frame is centered
    /// (1 - step) / 2 samples after its index. Use the six neighboring
    /// returns on that time grid for fifth-order Lagrange interpolation.
    pub fn aligned(&self) -> [f64; 2] {
        let head = self.lookahead();
        if head == 0 {
            return self.returns[0];
        }
        let age = head as f64 - (self.position + (self.rate - Self::BASE) * 0.5) / self.rate;
        let n = age as usize;
        let x = age - n as f64;
        let y = 1. - x;
        let a = y * (y + 1.) * (y + 2.);
        let b = x * (x + 1.) * (x + 2.);
        let weights = [
            a * x * (x + 1.) / 120.,
            -a * x * (x + 2.) / 24.,
            a * (x + 1.) * (x + 2.) / 12.,
            b * (y + 1.) * (y + 2.) / 12.,
            -b * y * (y + 2.) / 24.,
            b * y * (y + 1.) / 120.,
        ];
        let mut output = [0.; 2];
        for (weight, tap) in weights.into_iter().zip(&self.returns[n - 2..]) {
            for ch in 0..2 {
                output[ch] += tap[ch] * weight;
            }
        }
        output
    }

    /// Four-point reconstruction of a tank without a separate monitor
    /// head. Preserve the original same-sample path at the design rate.
    pub fn smooth(&self) -> [f64; 2] {
        if self.rate <= Self::BASE && self.position == 0. {
            return self.returns[0];
        }
        let x = self.position / self.rate;
        let a = (1. - x) * (2. - x);
        let b = (1. + x) * x;
        std::array::from_fn(|i| {
            a * (self.returns[2][i] * (1. + x) * 0.5 - self.returns[3][i] * x / 6.)
                + b * (self.returns[1][i] * (2. - x) * 0.5 - self.returns[0][i] * (1. - x) / 6.)
        })
    }

    /// Interpolate after the tick. At the tuning rate use the original
    /// same-frame signal, with no interpolation or additional latency.
    #[inline]
    pub fn output(&self) -> [f64; 2] {
        if self.rate <= Self::BASE && self.position == 0. {
            return self.returns[0];
        }
        self.interpolate()
    }

    #[inline]
    pub fn interpolate(&self) -> [f64; 2] {
        if self.rate == 0. {
            return [0.; 2];
        }
        let fraction = self.position / self.rate;
        std::array::from_fn(|ch| {
            let a = self.returns[1][ch];
            a + (self.returns[0][ch] - a) * fraction
        })
    }
}

#[test]
fn fractional_room_periods_conserve_area_and_count_all_updates() {
    for rate in [
        44100, 48000, 88199, 88200, 96000, 132299, 132300, 176400, 192000,
    ] {
        let mut clock = WetClock::default();
        let mut ticks = 0;
        let mut area = 0.;
        for i in 0..rate {
            let x = if (13..29).contains(&i) { 0.5 } else { 0. };
            if let Some(pair) = clock.input([x, 0.25], f64::from(rate)) {
                ticks += 1;
                assert!((pair[1] - 0.25).abs() < 1e-14);
                area += pair[0];
                clock.push(pair);
            }
            let out = clock.output();
            if rate == 44100 {
                assert_eq!(out, [x, 0.25]);
            } else if ticks >= 2 {
                assert!((out[1] - 0.25).abs() < 1e-14);
            }
        }
        assert_eq!(ticks, 44100);
        assert!((area * f64::from(rate) / 44100. - 8.).abs() < 1e-12);
    }
}

/// Linear interpolation between successive DSP frames. Call [`Self::advance`]
/// once per host frame, [`Self::push`] when it returns true, then read
/// [`Self::frame`]. The full-rate path has no interpolation delay.
#[derive(Debug)]
pub struct Interpolator {
    frames: [[f64; 2]; 4],
    endpoint: [f64; 2],
    position: usize,
    period: usize,
}

impl Default for Interpolator {
    fn default() -> Self {
        // Until the first rate change, every host frame is a DSP frame.
        Self {
            frames: [[0.0; 2]; 4],
            endpoint: [0.; 2],
            position: 0,
            period: 1,
        }
    }
}

impl Interpolator {
    /// A shorter period can start while the old cycle is still in progress.
    pub fn configure(&mut self, scale: f64) -> i32 {
        let period = (scale.floor() as usize).clamp(1, 4);
        if period != self.period {
            // The last DSP output is valid at any rate. Intermediate
            // frames from the previous time grid are no longer valid.
            self.frames.fill(self.endpoint);
            self.period = period;
            self.position = self.position.min(period - 1);
        }
        self.period as i32
    }

    /// Call after configuring the clock and before advancing the block.
    pub fn updates(&self, frames: usize) -> Updates {
        Updates {
            frames,
            first: self.period - 1 - self.position,
            period: self.period,
        }
    }

    /// Advance once per host frame. Supply one fresh frame on each wrap.
    #[inline]
    pub fn advance(&mut self) -> bool {
        self.position += 1;
        if self.position == self.period {
            self.position = 0;
            true
        } else {
            false
        }
    }

    #[inline]
    pub fn push(&mut self, next: [f64; 2]) {
        let previous = std::mem::replace(&mut self.endpoint, next);
        if self.period == 1 {
            self.frames[0] = next;
            return;
        }
        self.frames[0] = previous;
        for (channel, sample) in next.into_iter().enumerate() {
            let start = previous[channel];
            match self.period {
                4 => {
                    let middle = (start + sample) / 2.0;
                    self.frames[1][channel] = (start + middle) / 2.0;
                    self.frames[2][channel] = middle;
                    self.frames[3][channel] = (middle + sample) / 2.0;
                }
                3 => {
                    self.frames[1][channel] = (start + start + sample) / 3.0;
                    self.frames[2][channel] = (start + sample + sample) / 3.0;
                }
                _ => self.frames[1][channel] = (start + sample) / 2.0,
            }
        }
    }

    #[inline]
    pub fn frame(&self) -> [f64; 2] {
        self.frames[self.position]
    }
}

/// Reconstruct the wet signal and apply one two-point average per extra
/// host frame. The filter stages and the interpolation clock change rate
/// together so a dormant stage cannot replay an earlier signal.
#[derive(Debug, Default)]
pub struct Smoothed {
    clock: Interpolator,
    stages: [[f64; 2]; 3],
}

/// Host frames on which a slower processor will receive fresh input.
/// The first and last gaps decide whether a dormant stage has expired.
#[derive(Debug, Clone, Copy)]
pub struct Updates {
    frames: usize,
    first: usize,
    period: usize,
}

impl Updates {
    /// True if the current block will reach at least one DSP update.
    pub fn has_tick(self) -> bool {
        self.first < self.frames
    }

    /// Number of internal samples the configured clock will process in this block.
    pub fn count(self) -> usize {
        self.frames.saturating_sub(self.first).div_ceil(self.period)
    }

    /// Select one of a pair of alternating banks.
    #[must_use]
    pub fn alternating(mut self, skip_first: bool) -> Self {
        if skip_first {
            self.first += self.period;
        }
        self.period *= 2;
        self
    }

    /// Return true if the history expired before this block’s first active tick.
    /// Interior gaps between visits are too short to expire a stage.
    #[inline]
    pub fn expired_on_resume(self, idle: &mut crate::stages::Idle, enabled: bool) -> bool {
        if !enabled || !self.has_tick() {
            return idle.expired_on_resume(false, self.frames);
        }
        let remaining = self.frames - self.first - 1;
        let trailing = if remaining < self.period {
            remaining
        } else {
            remaining % self.period
        };
        idle.visit(self.first, trailing)
    }
}

impl Smoothed {
    /// Call after configuring the clock and before advancing the block.
    pub fn updates(&self, frames: usize) -> Updates {
        self.clock.updates(frames)
    }

    pub fn configure(&mut self, scale: f64) {
        let previous = self.clock.period;
        self.clock.configure(scale);
        if self.clock.period != previous {
            self.stages.fill(self.clock.endpoint);
        }
    }

    #[inline]
    pub fn advance(&mut self) -> bool {
        self.clock.advance()
    }

    #[inline]
    pub fn push(&mut self, next: [f64; 2]) {
        self.clock.push(next);
    }

    /// CrickBass takes its combo cabinet before the averages.
    #[inline]
    pub fn unfiltered(&self) -> [f64; 2] {
        self.clock.frame()
    }

    /// Advance the averages exactly once per host frame.
    #[inline]
    pub fn frame(&mut self) -> [f64; 2] {
        let mut frame = self.clock.frame();
        for previous in &mut self.stages[..self.clock.period - 1] {
            let delayed = std::mem::replace(previous, frame);
            frame = [(frame[0] + delayed[0]) * 0.5, (frame[1] + delayed[1]) * 0.5];
        }
        frame
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tick_forecast_matches_writes_across_partial_blocks_and_rate_changes() {
        let mut clock = WetClock::default();
        for rate in [48_000., 192_000., 88_199., 96_000.5, 44_100., 48_000.] {
            for len in [0, 1, 1, 3, 2, 512, 7, 257, 4096, 160] {
                let expected = clock.ticks(rate, len);
                let actual = (0..len)
                    .filter(|_| clock.input([1.; 2], rate).is_some())
                    .count();
                assert_eq!(actual, expected, "{rate} Hz, {len} frames");
            }
        }
    }

    #[test]
    fn inactive_periods_count_host_frames_even_between_updates() {
        use crate::stages::{HISTORY_FRAMES, Idle};

        // Compare the block clock to an explicit walk of every host frame.
        for period in 1..=4 {
            for phase in 0..period {
                let mut clock = super::Smoothed::default();
                clock.configure(f64::from(period));
                for _ in 0..phase {
                    clock.advance();
                }
                for mut gap in [0, HISTORY_FRAMES - 2, HISTORY_FRAMES - 1, HISTORY_FRAMES] {
                    let mut idle = Idle::default();
                    idle.expired_on_resume(false, gap);
                    for frames in [1, 2, 0, 7, 32, 2048, 3] {
                        for skip_first in [false, true] {
                            let updates = clock.updates(frames).alternating(skip_first);
                            let mut expected = false;
                            let mut skip = skip_first;
                            for _ in 0..frames {
                                let tick = clock.advance();
                                if tick && !skip {
                                    expected |= gap >= HISTORY_FRAMES;
                                    gap = 0;
                                } else {
                                    gap += 1;
                                }
                                if tick {
                                    skip = !skip;
                                }
                            }
                            assert_eq!(updates.expired_on_resume(&mut idle, true), expected);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn default_clock_runs_at_the_host_rate() {
        let mut clock = Interpolator::default();
        for _ in 0..8 {
            assert!(clock.advance());
            clock.push([0.5, -0.25]);
            assert_eq!(clock.frame(), [0.5, -0.25]);
        }
    }

    #[test]
    fn reconstructs_both_channels_in_time_order() {
        for (period, expected) in [
            (1, &[12.0][..]),
            (2, &[0.0, 6.0]),
            (3, &[0.0, 4.0, 8.0]),
            (4, &[0.0, 3.0, 6.0, 9.0]),
        ] {
            let mut clock = Interpolator::default();
            assert_eq!(clock.configure(f64::from(period)), period);
            for _ in 1..period {
                assert!(!clock.advance());
                assert_eq!(clock.frame(), [0.0; 2]);
            }
            assert!(clock.advance());
            clock.push([12.0, -24.0]);
            for &value in expected {
                assert_eq!(clock.frame(), [value, -2.0 * value]);
                clock.advance();
            }
            clock.push([12.0, -24.0]);
            assert_eq!(clock.frame(), [12.0, -24.0]);
        }
    }

    #[test]
    fn shortening_a_cycle_produces_a_new_frame_immediately() {
        let mut clock = Interpolator::default();
        clock.configure(4.0);
        for _ in 0..3 {
            assert!(!clock.advance());
        }
        clock.configure(1.0);
        assert!(clock.advance());
        clock.push([1.0, -1.0]);
        assert_eq!(clock.frame(), [1.0, -1.0]);
    }

    #[test]
    fn pair_averages_follow_the_causal_ramp_across_block_boundaries() {
        let mut playback = Smoothed::default();
        // In groups of three the ramp is 0, 0, 0, 4, 8, 12, 12, …
        for (i, expected) in [0., 0., 0., 1., 4., 8., 11., 12.].into_iter().enumerate() {
            playback.configure(3.);
            if playback.advance() {
                playback.push([12., -24.]);
            }
            if i == 3 {
                assert_eq!(playback.unfiltered(), [4., -8.]);
            }
            assert_eq!(playback.frame(), [expected, -2. * expected]);
        }
    }

    #[test]
    fn stale_pair_averages_cannot_bleed_into_a_new_period() {
        for prior in 1..=4 {
            for next in 1..=4 {
                let mut playback = Smoothed::default();
                for (period, level) in [(4, 8.), (prior, 0.25)] {
                    playback.configure(f64::from(period));
                    for _ in 0..24 {
                        if playback.advance() {
                            playback.push([level, -level]);
                        }
                        playback.frame();
                    }
                }
                playback.configure(f64::from(next));
                for _ in 0..12 {
                    if playback.advance() {
                        playback.push([0.25, -0.25]);
                    }
                    assert_eq!(playback.frame(), [0.25, -0.25]);
                }
            }
        }
    }

    #[test]
    fn thirds_stay_in_time_order_on_a_descending_ramp() {
        let mut clock = Interpolator::default();
        clock.configure(3.);
        for n in 0..18 {
            if clock.advance() {
                let v = f64::from(n + 1);
                clock.push([-v, 2. * v]);
            }
            let v = (f64::from(n) - 2.).max(0.);
            assert_eq!(clock.frame(), [-v, 2. * v]);
        }
    }

    #[test]
    fn returning_to_a_longer_cycle_cannot_resurrect_an_old_frame() {
        for period in [2., 3., 4.] {
            let mut clock = Interpolator::default();
            clock.configure(period);
            for _ in 0..12 {
                if clock.advance() {
                    clock.push([1., -2.]);
                }
            }
            clock.configure(1.);
            assert!(clock.advance());
            clock.push([0., 0.]);
            clock.configure(period);
            for _ in 0..12 {
                if clock.advance() {
                    clock.push([0., 0.]);
                }
                assert_eq!(clock.frame(), [0., 0.]);
            }
        }
    }
}
