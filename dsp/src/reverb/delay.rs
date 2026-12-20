//! Delay storage and cursor movement for the reverb networks.

type Frame = [f64; 2];

/// Split a nonnegative offset before adding the cursor. Adding first can
/// round up to the next slot while the blend still favors its neighbor.
#[inline]
pub(super) fn fractional_tap(write: usize, offset: f64) -> (usize, f64) {
    let whole = offset.floor();
    (write + whole as usize, offset - whole)
}

/// A single-tap line with its own cursor.
pub type Delay = Forward<f64>;

/// A stereo pair sharing one position. Both channels are always written,
/// advanced and read together, including on the first tick after retuning.
pub type StereoDelay = Forward<Frame>;

/// A forward ring of length N + 1. An impulse written on tick 0 is returned
/// on tick N. Shortening the active delay retains the cursor and history.
/// An allocation-free default passes through the input when moving buffers
/// out of a larger processor during reset.
#[derive(Debug, Default)]
pub struct Forward<T> {
    pub(super) samples: Box<[T]>,
    pub(super) write: usize,
}

impl<T: Copy + Default> Forward<T> {
    pub fn new(max_delay: usize) -> Self {
        Self {
            samples: vec![T::default(); max_delay + 1].into_boxed_slice(),
            write: usize::from(max_delay > 0),
        }
    }

    pub fn reset(&mut self) {
        self.clear_history();
        self.rewind();
    }

    pub(super) fn rewind(&mut self) {
        self.write = usize::from(self.samples.len() > 1);
    }

    /// Rewound preset lines discard old contents one slot at a time. Clear
    /// the next read before both the allpass lookahead and the delay output.
    pub(super) fn prime(&mut self, delay: usize, elapsed: usize) {
        if elapsed < delay || elapsed == 0 {
            let read = self.next(delay);
            self.samples[read] = T::default();
        }
    }

    pub fn clear_history(&mut self) {
        self.samples.fill(T::default());
    }

    pub fn current(&self) -> T {
        self.samples.get(self.write).copied().unwrap_or_default()
    }

    #[inline]
    pub(super) fn next(&self, delay: usize) -> usize {
        if self.write >= delay {
            0
        } else {
            self.write + 1
        }
    }

    /// Read the next slot without moving the cursor. At zero delay this
    /// reads the old slot before push overwrites it with the new input.
    #[inline]
    pub fn read_ahead(&self, delay: usize) -> T {
        self.samples
            .get(self.next(delay))
            .copied()
            .unwrap_or_default()
    }

    /// Write before advancing. Shortening the active ring past the previous
    /// cursor still writes that slot once, then wraps directly to slot zero.
    #[inline]
    pub fn push(&mut self, input: T, delay: usize) -> T {
        let Some(destination) = self.samples.get_mut(self.write) else {
            return input;
        };
        *destination = input;
        debug_assert!(delay < self.samples.len());
        self.write = self.next(delay);
        self.samples[self.write]
    }

    #[inline]
    pub fn process(&mut self, input: T) -> T {
        self.push(input, self.samples.len().saturating_sub(1))
    }
}

impl Delay {
    #[inline]
    pub fn allpass(&mut self, input: f64, delay: usize, coefficient: f64) -> f64 {
        let send = input - self.read_ahead(delay) * coefficient;
        send * coefficient + self.push(send, delay)
    }

    #[inline]
    pub fn fixed_allpass(&mut self, input: f64, coefficient: f64) -> f64 {
        self.allpass(input, self.samples.len().saturating_sub(1), coefficient)
    }
}

impl<T: Copy + Default> Forward<T> {
    /// Read before the next write. The most recently recorded sample
    /// has age one. Both heads can move on the same continuous history.
    #[inline]
    pub(super) fn slot(&mut self, age: usize) -> &mut T {
        let index = if self.write >= age {
            self.write - age
        } else {
            self.write + self.samples.len() - age
        };
        &mut self.samples[index]
    }
    #[inline]
    pub(super) fn at_age(&mut self, age: usize) -> T {
        *self.slot(age)
    }
    #[inline]
    pub(super) fn record(&mut self, input: T) {
        self.samples[self.write] = input;
        self.write = self.next(self.samples.len() - 1);
    }
}

impl StereoDelay {
    #[inline]
    pub fn allpass(&mut self, input: Frame, delay: usize, coefficient: f64) -> Frame {
        let ahead = self.read_ahead(delay);
        let send = std::array::from_fn(|ch| input[ch] - ahead[ch] * coefficient);
        let delayed = self.push(send, delay);
        std::array::from_fn(|ch| send[ch] * coefficient + delayed[ch])
    }
}

/// One backward step on an inclusive ring. Both zero and a cursor left
/// beyond a newly shortened ring resume at the active end.
#[inline]
pub fn reverse_index(cursor: usize, end: usize) -> usize {
    cursor.wrapping_sub(1).min(end)
}

/// Stereo allpass that reads one slot behind the cursor, stores the new frame,
/// then moves to the read slot. Zero wraps to the active delay, inclusive.
/// An impulse produces the coefficient immediately and the first echo after
/// exactly `delay` ticks. A bypassed stage stays frozen until the next call.
#[derive(Debug)]
pub struct ReverseAllpass {
    pub(super) samples: Box<[Frame]>,
    pub(super) write: usize,
    delay: usize,
    initial: usize,
    // Reads descend to zero. A retune can invalidate a suffix of the
    // current pass and a different suffix of the next pass. By the
    // second wrap every slot in the new ring has been overwritten.
    valid_prefix: usize,
    next_prefix: usize,
}

impl ReverseAllpass {
    pub fn new(maximum: usize, delay: usize) -> Self {
        assert!(delay > 0 && delay <= maximum);
        Self {
            samples: vec![[0.0; 2]; maximum + 1].into_boxed_slice(),
            write: 1,
            delay,
            initial: delay,
            valid_prefix: 0,
            next_prefix: 2,
        }
    }

    pub fn reset(&mut self) {
        self.write = 1;
        self.delay = self.initial;
        self.valid_prefix = 0;
        // Slots one and zero are both written before the first wrap.
        self.next_prefix = 2;
    }

    /// Discard all but the latest writes in a fixed delay. Reads descend
    /// from the next write slot, so the retained samples are immediately
    /// above it and may wrap through zero.
    pub(super) fn retain_recent(&mut self, writes: usize) {
        debug_assert_eq!(self.samples.len(), self.delay + 1);
        if writes >= self.delay {
            return;
        }
        let end = self.write + 1 + writes;
        if end <= self.samples.len() {
            self.valid_prefix = 0;
            self.next_prefix = self.next_prefix.min(end);
        } else {
            self.valid_prefix = self.valid_prefix.min(end - self.samples.len());
        }
    }

    /// A length change preserves the prefix the head has yet to play.
    /// Setting the same length leaves the entire echo intact. A shorter ring
    /// can leave the write slot outside it until the next sample is stored.
    pub fn retune(&mut self, delay: usize) {
        assert!(delay > 0 && delay < self.samples.len());
        if self.delay != delay {
            self.delay = delay;
            // The write slot is replaced before it can be read again.
            self.next_prefix = self.write + 1;
        }
    }

    /// Observe the next return without advancing the cursor. Several
    /// candidate routings can then share a single allpass write.
    #[inline]
    pub fn peek(&self) -> Frame {
        self.return_at(reverse_index(self.write, self.delay))
    }

    #[inline]
    fn return_at(&self, read: usize) -> Frame {
        let valid = if self.write == 0 {
            self.next_prefix
        } else {
            self.valid_prefix
        };
        if read < valid {
            self.samples[read]
        } else {
            [0.; 2]
        }
    }

    #[inline]
    pub fn process(&mut self, input: Frame, coefficient: f64) -> Frame {
        self.process_stored(input, coefficient, std::convert::identity)
    }

    // The current output uses the unmodified sample. Only the feedback
    // copy needs to settle in cascades that receive exact silence.
    #[inline]
    pub(super) fn process_stored(
        &mut self,
        input: Frame,
        coefficient: f64,
        store: impl Fn(f64) -> f64,
    ) -> Frame {
        let read = reverse_index(self.write, self.delay);
        let delayed = self.return_at(read);
        if self.write == 0 {
            self.valid_prefix = std::mem::replace(&mut self.next_prefix, self.samples.len());
        }
        let stored = std::array::from_fn(|ch| input[ch] - delayed[ch] * coefficient);
        self.samples[self.write] = stored.map(store);
        self.write = read;
        std::array::from_fn(|ch| stored[ch] * coefficient + delayed[ch])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tap_just_below_an_integer_stays_on_the_previous_pair() {
        let offset = 254.0_f64.next_down();
        assert_eq!(fractional_tap(3, offset), (256, offset - 253.0));
        assert_eq!(fractional_tap(3, 254.0), (257, 0.0));
    }

    #[test]
    fn a_forward_impulse_crosses_the_wrap_and_the_read_head_is_non_destructive() {
        let mut line = Delay::new(2);
        for _ in 0..2 {
            assert_eq!(line.process(1.0), 0.0);
            assert_eq!(line.process(0.0), 0.0);
            assert_eq!(line.read_ahead(2), 1.0);
            assert_eq!(line.process(0.0), 1.0);
        }
        line.reset();
        assert_eq!(line.fixed_allpass(1.0, 0.5), 0.5);
        assert_eq!(line.fixed_allpass(0.0, 0.5), 0.0);
        assert_eq!(line.fixed_allpass(0.0, 0.5), 0.75);
        assert_eq!(line.fixed_allpass(0.0, 0.5), 0.0);
        assert_eq!(line.fixed_allpass(0.0, 0.5), -0.375);
    }

    #[test]
    fn zero_delay_reads_old_history_before_passing_input_through() {
        let mut line = Delay::new(0);
        assert_eq!(line.process(0.75), 0.75);
        assert_eq!(line.read_ahead(0), 0.75);
        assert_eq!(line.process(-0.5), -0.5);
        line.reset();
        assert_eq!(line.read_ahead(0), 0.0);
    }

    #[test]
    fn stereo_predelay_keeps_frames_together_across_wrap_and_reset() {
        let mut line = StereoDelay::new(2);
        let storage = line.samples.as_ptr();
        for _ in 0..2 {
            assert_eq!(line.process([1.0, -2.0]), [0.0; 2]);
            assert_eq!(line.process([3.0, 4.0]), [0.0; 2]);
            assert_eq!(line.process([0.0; 2]), [1.0, -2.0]);
            line.reset();
            assert_eq!(storage, line.samples.as_ptr());
        }
    }

    #[test]
    fn stereo_allpass_reads_the_wrapped_tap_when_shortened() {
        let mut line = StereoDelay::new(4);
        assert_eq!(line.push([1.0, -1.0], 4), [0.0; 2]);
        assert_eq!(line.push([2.0, -2.0], 4), [0.0; 2]);
        assert_eq!(line.read_ahead(1), [0.0; 2]);
        assert_eq!(line.allpass([3.0, -3.0], 1, 0.5), [1.5, -1.5]);
        assert_eq!(line.allpass([0.0; 2], 1, 0.5), [0.75, -0.75]);
        assert_eq!(line.process([0.0; 2]), [2.0, -2.0]);
        assert_eq!(line.process([0.0; 2]), [3.0, -3.0]);
    }

    #[test]
    fn retaining_recent_allpass_writes_matches_clearing_old_slots() {
        for delay in 1..=31 {
            for start in 0..=2 * delay + 1 {
                for keep in 0..=delay + 1 {
                    let mut line = ReverseAllpass::new(delay, delay);
                    for i in 0..start {
                        line.process([i as f64 + 1., 0.], 0.);
                    }
                    line.retain_recent(keep);
                    for i in 0..=delay {
                        let age = delay - i;
                        let expected = if age > 0 && age <= start && age <= keep {
                            (start + 1 - age) as f64
                        } else {
                            0.
                        };
                        assert_eq!(
                            line.process([0.; 2], 0.),
                            [expected, 0.],
                            "delay {delay}, writes {start}, keep {keep}, age {age}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn repeated_trims_match_an_explicit_stereo_delay_with_feedback() {
        for delay in 1..=31 {
            let mut line = ReverseAllpass::new(delay, delay);
            let mut history = vec![[0.; 2]; delay];
            for i in 0..1024 {
                if i % 7 < 2 {
                    let keep = (13 * i + 3) % (delay + 1);
                    line.retain_recent(keep);
                    history[keep..].fill([0.; 2]);
                }
                let input = [(i % 11) as f64, -((i % 17) as f64)];
                let delayed = history[delay - 1];
                history.rotate_right(1);
                history[0] = std::array::from_fn(|ch| input[ch] - delayed[ch] * 0.5);
                let expected = std::array::from_fn(|ch| history[0][ch] * 0.5 + delayed[ch]);
                assert_eq!(
                    line.process(input, 0.5),
                    expected,
                    "delay {delay}, tick {i}"
                );
            }
        }
    }

    #[test]
    fn reverse_retuning_clears_only_the_read_suffix_and_keeps_the_write_slot() {
        let mut line = ReverseAllpass::new(5, 2);
        line.retune(5);
        let storage = line.samples.as_ptr();
        // The three inputs occupy slots 1, 0 and 5. The next write is at 4.
        for value in [1.0, 2.0, 3.0] {
            assert_eq!(line.process([value, -value], 0.0), [0.0; 2]);
        }
        line.retune(1);
        assert_eq!(line.process([4.0, -4.0], 0.0), [1.0, -1.0]);
        assert_eq!(line.samples[4], [4.0, -4.0]);
        assert_eq!(line.process([5.0, -5.0], 0.0), [2.0, -2.0]);
        line.retune(5);
        assert_eq!(line.process([0.0; 2], 0.0), [0.0; 2]);
        line.reset();
        assert_eq!(line.samples.as_ptr(), storage);
        assert_eq!(line.process([1.0, -0.5], 0.5), [0.5, -0.25]);
        assert_eq!(line.process([0.0; 2], 0.5), [0.0; 2]);
        assert_eq!(line.process([0.0; 2], 0.5), [0.75, -0.375]);
    }

    #[test]
    fn reverse_retunes_match_physical_clears_across_shrinks_wraps_and_resets() {
        const MAX: usize = 37;
        const INITIAL: usize = 4;
        let mut line = ReverseAllpass::new(MAX, INITIAL);
        let mut slots = [[0.0; 2]; MAX + 1];
        let mut write = 1;
        let mut delay = INITIAL;
        let mut random = 1_u32;
        for frame in 0..80_000 {
            random = random.wrapping_mul(1664525).wrapping_add(1013904223);
            if frame % 1201 == 0 {
                line.reset();
                slots.fill([0.; 2]);
                write = 1;
                delay = INITIAL;
            }
            if random % 4 == 1 || frame % 257 < 100 {
                let new = (random as usize >> 10) % MAX + 1;
                line.retune(new);
                if new != delay {
                    slots[write..].fill([0.; 2]);
                    delay = new;
                }
            }
            let read = if write == 0 || write - 1 > delay {
                delay
            } else {
                write - 1
            };
            let input = [f64::from(frame), -f64::from(frame)];
            let stored: Frame = std::array::from_fn(|ch| input[ch] - slots[read][ch] * 0.625);
            let expected: Frame = std::array::from_fn(|ch| stored[ch] * 0.625 + slots[read][ch]);
            slots[write] = stored;
            write = read;
            assert_eq!(
                line.process(input, 0.625),
                expected,
                "frame {frame}, delay {delay}"
            );
        }
    }
}
