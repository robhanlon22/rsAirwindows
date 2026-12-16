//! Fixed-capacity sample history for independently positioned taps.

/// Write once per frame, then read any number of taps. A delay of zero
/// reads the frame just written. Older frames survive a change of taps.
/// All storage is reserved at construction and cleared in place on reset.
#[derive(Debug)]
pub struct History<T, const N: usize> {
    frames: Box<[T]>,
    newest: usize,
}

impl<T: Copy + Default, const N: usize> Default for History<T, N> {
    fn default() -> Self {
        const { assert!(N > 0) }
        Self {
            frames: vec![T::default(); N].into_boxed_slice(),
            newest: 0,
        }
    }
}

impl<T: Copy + Default, const N: usize> History<T, N> {
    pub fn reset(&mut self) {
        self.frames.fill(T::default());
        self.newest = 0;
    }

    #[inline]
    pub fn push(&mut self, frame: T) {
        self.newest = self.newest.checked_sub(1).unwrap_or(N - 1);
        self.frames[self.newest] = frame;
    }

    /// Read a frame without moving the write head.
    ///
    /// # Panics
    ///
    /// Panics if `delay` exceeds the oldest retained sample, `N - 1`.
    #[inline]
    pub fn at(&self, delay: usize) -> T {
        assert!(delay < N, "tap exceeds history");
        self.frames[(self.newest + delay) % N]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moving_taps_read_the_last_n_frames_across_every_wrap() {
        let mut history = History::<[i32; 2], 5>::default();
        for newest in 1..=31 {
            history.push([newest, -newest]);
            for delay in [4, 1, 0, 3, 2, 4] {
                let expected = (newest - i32::try_from(delay).unwrap()).max(0);
                assert_eq!(history.at(delay), [expected, -expected]);
            }
        }
        history.reset();
        for delay in 0..5 {
            assert_eq!(history.at(delay), [0, 0]);
        }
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
