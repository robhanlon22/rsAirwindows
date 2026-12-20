//! Fixed-capacity sample history for independently positioned taps.

/// Write once per frame, then read any number of taps. A delay of zero
/// reads the frame just written. Older frames survive a change of taps.
/// All storage is reserved at construction and cleared in place on reset.
#[derive(Debug)]
pub struct History<T, const N: usize> {
    frames: Box<[T; N]>,
    newest: usize,
}

impl<T: Copy + Default, const N: usize> Default for History<T, N> {
    fn default() -> Self {
        const { assert!(N > 0) }
        Self {
            // Build on the heap even for long delay lines. The fixed
            // extent also proves that modulo-N reads are in bounds.
            frames: vec![T::default(); N]
                .try_into()
                .unwrap_or_else(|_| unreachable!("constructed exactly N frames")),
            newest: 0,
        }
    }
}

impl<T: Copy + Default, const N: usize> History<T, N> {
    /// Borrow the retained frames from newest to oldest, split at the wrap.
    /// The first slice always contains at least the newest frame.
    #[inline]
    #[must_use]
    pub fn as_slices(&self) -> (&[T], &[T]) {
        let (older, newer) = self.frames.split_at(self.newest);
        (newer, older)
    }

    /// Update every retained sample in storage order, keeping the write head.
    pub fn for_each_mut(&mut self, update: impl FnMut(&mut T)) {
        self.frames.iter_mut().for_each(update);
    }

    pub fn reset(&mut self) {
        self.frames.fill(T::default());
        self.newest = 0;
    }

    /// Return the frame that just left the history. Until N writes have
    /// filled it, the retiring frame is the default value.
    #[inline]
    pub fn push(&mut self, frame: T) -> T {
        self.newest = self.newest.checked_sub(1).unwrap_or(N - 1);
        std::mem::replace(&mut self.frames[self.newest], frame)
    }

    /// Read a frame without moving the write head.
    ///
    /// # Panics
    ///
    /// Panics if `delay` exceeds the oldest retained sample, `N - 1`.
    #[inline]
    #[must_use]
    pub fn at(&self, delay: usize) -> T {
        assert!(delay < N, "tap exceeds history");
        self.frames[(self.newest + delay) % N]
    }
}

/// A long recording whose taps may move anywhere after a reset.
/// Invalidate it in constant time without returning a pre-reset sample.
#[derive(Debug)]
pub struct Recording<T, const N: usize> {
    history: History<T, N>,
    written: usize,
}

impl<T: Copy + Default, const N: usize> Default for Recording<T, N> {
    fn default() -> Self {
        Self {
            history: History::default(),
            written: 0,
        }
    }
}

impl<T: Copy + Default, const N: usize> Recording<T, N> {
    #[inline]
    pub fn recorded(&self) -> super::window::Recorded<'_, T> {
        self.history.recorded(self.written)
    }

    #[cfg(test)]
    pub(crate) fn allocation(&self) -> *const T {
        self.history.frames.as_ptr()
    }

    pub fn reset(&mut self) {
        self.written = 0;
    }

    pub fn push(&mut self, frame: T) {
        self.history.push(frame);
        self.written = (self.written + 1).min(N);
    }

    pub fn at(&self, delay: usize) -> T {
        if delay < self.written {
            self.history.at(delay)
        } else {
            T::default()
        }
    }
}

impl<const N: usize> Recording<[f64; 2], N> {
    /// Read an integer tap from the 44.1 kHz design on the continuous
    /// host timeline. A zero age always refers to the current input.
    #[inline]
    pub fn at_design(&self, age: usize, scale: f64) -> [f64; 2] {
        let frames = age as f64 * scale;
        if frames.fract() == 0. {
            return self.at(frames as usize);
        }
        let tap = super::FractionalTap::new(frames);
        std::array::from_fn(|ch| tap.read(|i| self.at(i)[ch]))
    }
}

impl<const CHANNELS: usize, const N: usize> History<[f64; CHANNELS], N>
where
    [f64; CHANNELS]: Default,
{
    /// Record every channel even for a zero delay, so a later change
    /// always reads the most recent audio. Fractional taps interpolate
    /// between the two neighboring frames.
    ///
    /// # Panics
    ///
    /// Panics if either requested frame falls outside the history.
    #[inline]
    pub fn push_delayed(&mut self, input: [f64; CHANNELS], delay: f64) -> [f64; CHANNELS] {
        self.push(input);
        if delay == 0. {
            return input;
        }
        let age = delay as usize;
        let a = self.at(age);
        let mix = delay.fract();
        if mix == 0. {
            return a;
        }
        let b = self.at(age + 1);
        std::array::from_fn(|i| a[i] * (1. - mix) + b[i] * mix)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moving_taps_read_the_last_n_frames_across_every_wrap() {
        let mut history = History::<[i32; 2], 5>::default();
        for newest in 1_i32..=31 {
            let previous = (newest - 5).max(0);
            assert_eq!(history.push([newest, -newest]), [previous, -previous]);
            let (head, tail) = history.as_slices();
            assert!(!head.is_empty());
            assert_eq!(head.len() + tail.len(), 5);
            for (age, &frame) in head.iter().chain(tail).enumerate() {
                assert_eq!(frame, history.at(age));
            }
            for delay in [4, 1, 0, 3, 2, 4] {
                let expected = (newest - i32::try_from(delay).expect("at most four frames")).max(0);
                assert_eq!(history.at(delay), [expected, -expected]);
            }
        }
        history.reset();
        for delay in 0..5 {
            assert_eq!(history.at(delay), [0, 0]);
        }
    }

    #[test]
    fn zero_delay_still_records_both_sides_across_wrap() {
        let mut history = History::<[f64; 2], 4>::default();
        for i in 0..7 {
            let x = f64::from(i);
            let pair = [x, x * 2.];
            assert_eq!(history.push_delayed(pair, 0.), pair);
        }
        assert_eq!(history.push_delayed([7., 14.], 1.25), [5.75, 11.5]);
        assert_eq!(history.push_delayed([8., 16.], 3.), [5., 10.]);
    }

    #[test]
    fn a_single_slot_always_holds_the_latest_sample() {
        let mut history = History::<f64, 1>::default();
        for input in [1.0, -1.0, 0.5] {
            history.push(input);
            assert_eq!(history.at(0), input);
        }
    }
}
