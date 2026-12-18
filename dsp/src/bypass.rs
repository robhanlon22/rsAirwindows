//! Latency-compensated dry signal for the native adapters.

/// Stereo history shared by the host adapters. Feed it the input before
/// processing each block, including blocks where the effect is audible.
#[derive(Debug, Default)]
pub struct DryDelay {
    history: Box<[[f64; 2]]>,
    len: usize,
    next: usize,
}

impl DryDelay {
    /// Allocate at setup using the effect's maximum latency in samples.
    pub fn new(latency: u32) -> Self {
        Self {
            history: vec![[0.0; 2]; latency as usize].into_boxed_slice(),
            len: latency as usize,
            next: 0,
        }
    }

    /// Select a delay within the maximum reserved at setup. Discard audio
    /// from a previous configuration when the wet filters restart.
    ///
    /// # Panics
    /// Panics if the delay exceeds the capacity passed to [Self::new].
    pub fn set_latency(&mut self, samples: u32) {
        let len = samples as usize;
        if self.len != len {
            assert!(
                len <= self.history.len(),
                "requested {len} frames of bypass delay, reserved {}",
                self.history.len()
            );
            self.len = len;
            self.reset();
        }
    }

    /// Clear pending samples without reallocating on the audio thread.
    pub fn reset(&mut self) {
        self.history.fill([0.0; 2]);
        self.next = 0;
    }

    /// Update history when the host already knows it will use the wet output.
    pub fn advance(&mut self, left: &[f64], right: &[f64]) {
        if self.len != 0 {
            // A full turn overwrites every earlier frame. The physical
            // cursor can differ, but the next dry sample is the same.
            let skip = left.len().min(right.len()).saturating_sub(self.len);
            self.capture(&left[skip..], &right[skip..], |_, _| {});
        }
    }

    /// Emit each delayed frame to the host's own scratch buffers. The index
    /// starts at zero for every block or automation segment.
    pub fn capture(&mut self, left: &[f64], right: &[f64], mut write: impl FnMut(usize, [f64; 2])) {
        for (i, (&l, &r)) in left.iter().zip(right).enumerate() {
            let mut frame = [l, r];
            if self.len != 0 {
                std::mem::swap(&mut frame, &mut self.history[self.next]);
                self.next += 1;
                if self.next == self.len {
                    self.next = 0;
                }
            }
            write(i, frame);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_latency_passes_both_channels_at_full_precision() {
        let mut delay = DryDelay::new(0);
        let mut dry = [[0.0; 2]; 2];
        let value = 0.5 + f64::EPSILON;
        delay.capture(&[value, 1.0], &[-1.0, -value], |i, frame| dry[i] = frame);
        assert_eq!(dry, [[value, -1.0], [1.0, -value]]);
    }

    #[test]
    fn setup_changes_restart_only_when_delay_changes() {
        let mut delay = DryDelay::new(84);
        let storage = delay.history.as_ptr();
        for samples in [80, 0, 64, 84, 80] {
            delay.set_latency(samples);
            delay.advance(&[1.0], &[-1.0]);
            delay.set_latency(samples);
            delay.capture(&[2.0; 85], &[-2.0; 85], |i, frame| {
                let expected = match (i + 1).cmp(&(samples as usize)) {
                    std::cmp::Ordering::Less => 0.0,
                    std::cmp::Ordering::Equal => 1.0,
                    std::cmp::Ordering::Greater => 2.0,
                };
                assert_eq!(frame, [expected, -expected]);
            });
            assert_eq!(storage, delay.history.as_ptr());
        }
    }

    #[test]
    fn wet_history_keeps_the_same_tail_as_capturing_every_sample() {
        let mut wet = DryDelay::new(84);
        let mut reference = DryDelay::new(84);
        let left: Vec<_> = (1..=512).map(f64::from).collect();
        let right: Vec<_> = left.iter().map(|x| -x).collect();
        for latency in [1, 3, 84, 0, 2] {
            wet.set_latency(latency);
            reference.set_latency(latency);
            for frames in [1, 0, 3, 7, 81, 84, 85, 512] {
                wet.advance(&left[..frames], &right[..frames]);
                reference.capture(&left[..frames], &right[..frames], |_, _| {});
                let mut expected = [[0.0; 2]; 85];
                reference.capture(&left[..85], &right[..85], |i, frame| expected[i] = frame);
                wet.capture(&left[..85], &right[..85], |i, frame| {
                    assert_eq!(frame, expected[i]);
                });
            }
        }
    }

    #[test]
    fn wet_history_wraps_across_segments_and_resets_in_place() {
        let mut delay = DryDelay::new(2);
        let storage = delay.history.as_ptr();
        delay.advance(&[1.0, 2.0, 3.0], &[-1.0, -2.0, -3.0]);
        let mut dry = [[0.0; 2]; 3];
        delay.capture(&[4.0, 5.0, 6.0], &[-4.0, -5.0, -6.0], |i, frame| {
            dry[i] = frame;
        });
        assert_eq!(dry, [[2.0, -2.0], [3.0, -3.0], [4.0, -4.0]]);
        delay.reset();
        assert_eq!(storage, delay.history.as_ptr());
        delay.capture(&[7.0; 3], &[-7.0; 3], |i, frame| dry[i] = frame);
        assert_eq!(dry, [[0.0; 2], [0.0; 2], [7.0, -7.0]]);
    }
}
