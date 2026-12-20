//! Retire abandoned ring slots without scanning or clearing the delay on an edit.

use super::delay::{Forward, StereoDelay};

type Frame = [f64; 2];

/// Each trip around a forward line overwrites a prefix. Only the longest
/// prefix in the current and previous buffer spans can still be audible.
/// Count time at wrap, using the actual number of writes in the lap.
#[derive(Debug, Default)]
struct RecentWrites {
    elapsed: usize,
    longest: usize,
    readable: usize,
}

impl RecentWrites {
    #[inline]
    fn push<T: Copy + Default>(
        &mut self,
        line: &mut Forward<T>,
        input: T,
        delay: usize,
        span: usize,
    ) -> T {
        let cursor = line.write;
        let output = line.push(input, delay);
        if line.write == 0 {
            self.wrap(cursor + 1, span);
        } else if line.write >= self.readable {
            return T::default();
        }
        output
    }

    #[inline]
    fn read<T: Copy + Default>(&self, line: &Forward<T>, slot: usize) -> T {
        if slot < line.write.max(self.readable) {
            line.samples[slot]
        } else {
            T::default()
        }
    }

    #[inline]
    fn wrap(&mut self, written: usize, span: usize) {
        self.longest = self.longest.max(written);
        self.elapsed += written;
        if self.elapsed >= span {
            self.elapsed -= span;
            self.readable = std::mem::take(&mut self.longest);
        } else {
            self.readable = self.readable.max(written);
        }
    }
}

/// A forward delay that keeps recent samples through size changes but
/// discards the abandoned end of a shortened ring. Fixed delays and rooms
/// that intentionally recall those samples use [super::Delay] directly.
#[derive(Debug)]
pub struct VariableDelay<T> {
    pub(super) line: Forward<T>,
    recent: RecentWrites,
    span: usize,
}

impl<T: Copy + Default> VariableDelay<T> {
    pub fn new(max_delay: usize) -> Self {
        Self::with_span(max_delay, max_delay + 1)
    }

    // Lines sharing a control can keep the same amount of history,
    // even when some lines have shorter physical buffers.
    pub(super) fn with_span(max_delay: usize, span: usize) -> Self {
        debug_assert!(max_delay < span);
        Self {
            line: Forward::new(max_delay),
            recent: RecentWrites::default(),
            span,
        }
    }

    pub fn reset(&mut self) {
        // Only slot zero can be read before the first lap writes it.
        // The remaining slots stay hidden until each is overwritten.
        self.line.rewind();
        self.line.samples[0] = T::default();
        self.recent = RecentWrites::default();
    }

    // Before the next write, the current lap has already refreshed
    // every slot below the cursor. The rest belong to earlier laps.
    #[inline]
    pub(super) fn read(&self, slot: usize) -> T {
        self.recent.read(&self.line, slot)
    }

    #[inline]
    pub fn push(&mut self, input: T, delay: usize) -> T {
        self.recent.push(&mut self.line, input, delay, self.span)
    }

    /// A moving read head needs the whole line even at minimum length.
    #[inline]
    pub(super) fn record(&mut self, input: T) {
        self.push(input, self.line.samples.len() - 1);
    }

    /// Read before recording. An age of one is the last completed write.
    #[inline]
    pub(super) fn past(&self, age: usize) -> T {
        let cursor = self.line.write;
        debug_assert!((1..self.line.samples.len()).contains(&age));
        self.read(if cursor >= age {
            cursor - age
        } else {
            cursor + self.line.samples.len() - age
        })
    }
}

/// Predelay and bass lines shorten as the tank clock slows. One write
/// can take 2,001 host frames, so counting writes alone can preserve a
/// sample in a skipped slot for minutes.
#[derive(Debug)]
pub(crate) struct CompensatedDelay<T> {
    line: Forward<T>,
    active: usize,
    previous_delay: usize,
    span: usize,
    window: usize,
    longest: usize,
    readable: usize,
}

impl<T: Copy + Default> CompensatedDelay<T> {
    pub(crate) fn new(max_delay: usize) -> Self {
        // At full speed the legacy clock ticks once every two frames.
        // Round up to keep the window calculation a mask.
        let span = (2 * (max_delay + 1)).next_power_of_two();
        Self {
            line: Forward::new(max_delay),
            active: 0,
            previous_delay: 0,
            span,
            window: 0,
            longest: 0,
            readable: 0,
        }
    }

    pub(crate) fn reset(&mut self) {
        self.line.rewind();
        self.line.samples[0] = T::default();
        self.active = 0;
        self.previous_delay = 0;
        self.window = 0;
        self.longest = 0;
        self.readable = 0;
    }

    #[inline]
    pub(crate) fn push(&mut self, input: T, delay: usize, frame: usize) -> T {
        let previous = std::mem::replace(&mut self.previous_delay, delay);
        let written = self.line.write + 1;
        let output = self.line.push(input, delay);
        let slot = self.line.write;
        // The last complete lap remains audible even if the host
        // stretches the next lap. Only a wrap or growth needs the clock.
        if slot != 0 && slot < self.active {
            return output;
        }
        let window = frame & !(self.span - 1);
        if self.window != window {
            let previous = std::mem::take(&mut self.longest);
            self.readable = if window.wrapping_sub(self.window) == self.span {
                previous
            } else {
                0
            };
            self.window = window;
        }
        if slot == 0 {
            // A DeRez edit exactly on the old wrap still completes the
            // full lap. An earlier wrap abandons the shortened part.
            self.active = if written == previous + 1 {
                written
            } else {
                delay + 1
            };
            self.longest = self.longest.max(written);
            self.readable = self.readable.max(written);
        } else if slot >= self.readable {
            return T::default();
        }
        output
    }
}

/// History for rooms where a single control resizes a bank of delays.
/// Use the longest line for the entire bank so moving a short reflection
/// preserves the longer echoes it feeds. After a lap and two spans at one
/// size, ordinary delay reads suffice until the next edit.
#[derive(Debug)]
pub struct RoomHistory<const ROWS: usize, const TAPS: usize> {
    recent: [[RecentWrites; TAPS]; ROWS],
    pub(super) lengths: [[usize; TAPS]; ROWS],
    size: Option<f64>,
    ticks: usize,
    remaining: usize,
    span: usize,
}

impl<const ROWS: usize, const TAPS: usize> Default for RoomHistory<ROWS, TAPS> {
    fn default() -> Self {
        Self {
            recent: std::array::from_fn(|_| std::array::from_fn(|_| RecentWrites::default())),
            lengths: [[0; TAPS]; ROWS],
            size: None,
            ticks: 0,
            remaining: 0,
            span: 0,
        }
    }
}

impl<const ROWS: usize, const TAPS: usize> RoomHistory<ROWS, TAPS> {
    /// Select the tracked path for the entire block on a size change.
    /// Ignore edits between internal ticks, including at high host rates.
    #[inline]
    pub fn prepare(
        &mut self,
        size: f64,
        updates: crate::resample::Updates,
        delays: &[[StereoDelay; TAPS]; ROWS],
        lengths: impl FnOnce(f64) -> [[usize; TAPS]; ROWS],
    ) -> bool {
        self.prepare_ticks(size, updates.count(), delays, lengths)
    }

    #[inline]
    pub(super) fn prepare_ticks(
        &mut self,
        size: f64,
        ticks: usize,
        delays: &[[StereoDelay; TAPS]; ROWS],
        lengths: impl FnOnce(f64) -> [[usize; TAPS]; ROWS],
    ) -> bool {
        if ticks == 0 {
            return false;
        }
        if self.size != Some(size) {
            self.retune(delays, size, lengths(size));
        }
        let moving = self.remaining != 0;
        self.ticks = self.ticks.wrapping_add(ticks);
        self.remaining = self.remaining.saturating_sub(ticks);
        moving
    }

    fn retune(
        &mut self,
        delays: &[[StereoDelay; TAPS]; ROWS],
        size: f64,
        lengths: [[usize; TAPS]; ROWS],
    ) {
        if self.size.is_none() {
            self.span = delays
                .iter()
                .flatten()
                .map(|line| line.samples.len())
                .fold(1, usize::max);
            // A physical ring starts at slot one. At zero delay only
            // the first write reaches it, so the active lap (slot zero)
            // cannot describe that initial write until it has expired.
            if lengths.iter().flatten().any(|&length| length == 0) {
                self.remaining = 3 * self.span;
            }
        } else {
            if self.remaining == 0 {
                // Recover complete laps at the old size from the clock.
                // Each line starts at slot one, with slot zero already silent.
                for (r, row) in delays.iter().enumerate() {
                    for (i, line) in row.iter().enumerate() {
                        let lap = self.lengths[r][i] + 1;
                        let elapsed =
                            self.ticks.wrapping_add(1).wrapping_sub(line.write) % self.span;
                        self.recent[r][i] = RecentWrites {
                            elapsed,
                            longest: if elapsed >= lap { lap } else { 0 },
                            readable: lap,
                        };
                    }
                }
            }
            self.remaining = 3 * self.span;
        }
        self.size = Some(size);
        self.lengths = lengths;
    }

    /// Pass the result of [Self::prepare] as the same constant for every tap in a block.
    #[inline]
    pub fn push<const MOVING: bool>(
        &mut self,
        row: usize,
        tap: usize,
        line: &mut StereoDelay,
        input: Frame,
    ) -> Frame {
        let length = self.lengths[row][tap];
        if MOVING {
            self.recent[row][tap].push(line, input, length, self.span)
        } else {
            line.push(input, length)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slow_clock_preserves_active_delay_slots_and_expires_skipped_slots() {
        // Slot 100 holds the impulse. Lower DeRez for a complete short
        // lap, then raise it for only the tick on every 2,000th frame.
        // The head advances in the long line without wrapping again.
        for shorten in [true, false] {
            let mut ring = CompensatedDelay::new(15_000);
            for slot in 1..=200 {
                ring.push(usize::from(slot == 100), 15_000, slot * 2);
            }
            let mut frame = 400;
            if shorten {
                for _ in 0..9 {
                    frame += 2001;
                    ring.push(0, 7, frame);
                }
            } else {
                for _ in 201..=15_000 {
                    frame += 2;
                    ring.push(0, 15_000, frame);
                }
            }
            for slot in 1..=100 {
                frame += 2000;
                let actual = ring.push(0, 15_000, frame);
                assert_eq!(actual, usize::from(!shorten && slot == 100));
            }
        }
    }

    #[test]
    fn compensated_reads_match_per_slot_times_through_wrap_and_reset() {
        let mut seed = 1_u32;
        let mut ring = CompensatedDelay::new(23);
        let mut samples = [0; 24];
        let mut times = [0; 24];
        let mut cursor = 1;
        let mut active = 0;
        let mut previous_delay = 0;
        let mut frame = usize::MAX - 2048;
        for i in 1..=32_768 {
            if i % 5003 == 0 {
                ring.reset();
                cursor = 1;
                samples.fill(0);
                active = 0;
                previous_delay = 0;
                frame = 0;
            }
            seed = seed.wrapping_mul(16807);
            frame = frame.wrapping_add(1 + (seed as usize % 11));
            let delay = ((seed >> 16) as usize) % 24;
            let group = frame / 64;
            samples[cursor] = i;
            if cursor >= delay {
                times[..=cursor].fill(group);
                active = if previous_delay == cursor {
                    cursor
                } else {
                    delay
                };
                cursor = 0;
            } else {
                cursor += 1;
            }
            previous_delay = delay;
            let expected = if cursor <= active
                || times[cursor] == group
                || times[cursor] == (frame.wrapping_sub(64) / 64)
            {
                samples[cursor]
            } else {
                0
            };
            assert_eq!(
                ring.push(i, delay, frame),
                expected,
                "tick {i}, slot {cursor}"
            );
        }
    }

    #[test]
    fn growing_after_one_zero_length_write_keeps_the_first_sample() {
        let mut lines = [[StereoDelay::new(4)]];
        let mut history = RoomHistory::default();
        for (size, input, expected) in [(0., 1., 0.), (4., 0., 1.)] {
            let moving = history.prepare_ticks(size, 1, &lines, |s| [[s as usize]]);
            let out = if moving {
                history.push::<true>(0, 0, &mut lines[0][0], [input; 2])
            } else {
                history.push::<false>(0, 0, &mut lines[0][0], [input; 2])
            };
            assert_eq!(out, [expected; 2]);
        }
    }

    #[test]
    fn growing_a_delay_keeps_recent_audio_but_discards_abandoned_slots() {
        for pause in [1, 12] {
            let mut line = VariableDelay::new(4);
            line.push(0.0, 4);
            line.push(1.0, 0);
            for _ in 0..pause {
                line.push(0.0, 0);
            }
            assert_eq!(line.push(0.0, 4), 0.0);
            assert_eq!(line.push(0.0, 4), if pause == 1 { 1.0 } else { 0.0 });
        }
    }

    #[test]
    fn a_moving_delay_matches_the_write_time_of_each_slot() {
        for capacity in 1..=29 {
            let mut ring = VariableDelay::new(capacity - 1);
            let mut written = vec![0; capacity];
            let mut cursor = usize::from(capacity != 1);
            let mut seed = 1_u32;
            for time in 1..=8192 {
                seed = seed.wrapping_mul(16_807);
                let delay = seed as usize % capacity;
                written[cursor] = time;
                cursor = if cursor >= delay { 0 } else { cursor + 1 };
                let actual = ring.push(time, delay);
                let stamp = written[cursor];
                if time - stamp < capacity {
                    assert_eq!(actual, stamp);
                } else if time - stamp >= 2 * capacity {
                    assert_eq!(actual, 0);
                } else {
                    assert!(actual == 0 || actual == stamp);
                }
            }
            ring.reset();
            for _ in 0..capacity {
                assert_eq!(ring.push(0, capacity - 1), 0);
            }
        }
    }

    #[test]
    fn random_access_taps_match_physical_clears_even_with_a_longer_shared_span() {
        let mut seed = 1_u32;
        for (capacity, span) in [(1, 1), (7, 7), (11, 43)] {
            let mut ring = VariableDelay::with_span(capacity - 1, span);
            for _ in 0..capacity {
                ring.push(99, capacity - 1);
            }
            ring.reset();
            for i in 0..capacity {
                assert_eq!(ring.read(i), 0);
            }
            if capacity > 1 {
                assert_eq!(ring.line.samples[1], 99);
            }
            let mut written = vec![0; capacity];
            let mut samples = vec![0; capacity];
            let mut cursor = usize::from(capacity > 1);
            let mut lap = 0;
            for time in 1..=8192 {
                seed = seed.wrapping_mul(16_807);
                let delay = seed as usize % capacity;
                written[cursor] = lap / span;
                samples[cursor] = time;
                cursor += 1;
                if cursor > delay {
                    lap += cursor;
                    cursor = 0;
                    for (sample, &group) in samples.iter_mut().zip(&written) {
                        if group + 1 < lap / span {
                            *sample = 0;
                        }
                    }
                }
                assert_eq!(ring.push(time, delay), samples[cursor]);
                for (i, &expected) in samples.iter().enumerate() {
                    assert_eq!(ring.read(i), expected);
                }
            }
        }
    }

    #[test]
    fn room_changes_keep_recent_audio_and_match_per_slot_timestamps() {
        // Include holds long enough to take the untracked path and edits
        // between two ticks that must do nothing at all.
        for rate in [1., 2., 4.] {
            let mut clock = crate::resample::Interpolator::default();
            clock.configure(rate);
            let mut history = RoomHistory::default();
            let mut delays = [[StereoDelay::new(17), StereoDelay::new(5)]];
            let mut buffer = [[[0.0; 2]; 18]; 2];
            let mut stamps = [[0; 18]; 2];
            let mut cursor = [1; 2];
            let mut ticks = 0;
            let mut settled = false;
            let mut moving_before = false;
            for block in 0..500 {
                let count = [1, 3, 7, 1, 32, 5, 2][block % 7];
                let control = match block % 100 {
                    0..=32 => 1.,
                    33..=67 => 0.,
                    _ => (block * 7 % 19) as f64 / 18.,
                };
                let lengths = |s| [[(17.0 * s) as usize, (5.0 * s) as usize]];
                let updates = clock.updates(count);
                let moving = history.prepare(control, updates, &delays, lengths);
                if updates.has_tick() {
                    settled |= moving_before && !moving;
                    moving_before = moving;
                }
                for _ in 0..count {
                    if !clock.advance() {
                        continue;
                    }
                    let input = [ticks as f64 + 1., -(ticks as f64)];
                    for (i, line) in delays[0].iter_mut().enumerate() {
                        let w = cursor[i];
                        buffer[i][w] = input;
                        stamps[i][w] = (ticks + 1 - w) / 18;
                        let next = if w >= lengths(control)[0][i] {
                            0
                        } else {
                            w + 1
                        };
                        cursor[i] = next;
                        let expected = if stamps[i][next] + 1 < (ticks + 2 - next) / 18 {
                            [0.; 2]
                        } else {
                            buffer[i][next]
                        };
                        let actual = if moving {
                            history.push::<true>(0, i, line, input)
                        } else {
                            history.push::<false>(0, i, line, input)
                        };
                        assert_eq!(
                            actual, expected,
                            "rate {rate}, block {block}, tick {ticks}, tap {i}"
                        );
                    }
                    ticks += 1;
                }
            }
            assert!(settled);
        }
    }
}
