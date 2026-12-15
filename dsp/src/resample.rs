//! Reconstruct the host-rate signal for processors that run once every 1–4 frames.

#[derive(Debug)]
pub struct Interpolator {
    frames: [[f64; 2]; 5],
    position: usize,
    period: usize,
}

impl Default for Interpolator {
    fn default() -> Self {
        // Until the first rate change, every host frame is a DSP frame.
        Self {
            frames: [[0.0; 2]; 5],
            position: 0,
            period: 1,
        }
    }
}

impl Interpolator {
    /// A shorter period can start while the old cycle is still in progress.
    pub fn configure(&mut self, scale: f64) -> i32 {
        self.period = (scale.floor() as usize).clamp(1, 4);
        self.position = self.position.min(self.period - 1);
        self.period as i32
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
        if self.period == 1 {
            self.frames[0] = next;
            return;
        }
        self.frames[0] = self.frames[self.period];
        for (channel, sample) in next.into_iter().enumerate() {
            let start = self.frames[0][channel];
            match self.period {
                4 => {
                    let middle = (start + sample) / 2.0;
                    self.frames[1][channel] = (start + middle) / 2.0;
                    self.frames[2][channel] = middle;
                    self.frames[3][channel] = (middle + sample) / 2.0;
                }
                3 => {
                    // The original reads the two-thirds slot first.
                    self.frames[1][channel] = (start + sample + sample) / 3.0;
                    self.frames[2][channel] = (start + start + sample) / 3.0;
                }
                _ => self.frames[1][channel] = (start + sample) / 2.0,
            }
        }
        self.frames[self.period] = next;
    }

    #[inline]
    pub fn frame(&self) -> [f64; 2] {
        self.frames[self.position]
    }

    /// Optional cascaded pair averages, one for every extra frame of spacing.
    #[inline]
    pub fn smooth(&self, mut sample: f64, history: &mut [f64; 3]) -> f64 {
        for previous in history[..self.period - 1].iter_mut().rev() {
            sample = (sample + std::mem::replace(previous, sample)) * 0.5;
        }
        sample
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_clock_runs_at_the_host_rate() {
        let mut clock = Interpolator::default();
        assert_eq!(clock.smooth(0.25, &mut [0.0; 3]), 0.25);
        for _ in 0..8 {
            assert!(clock.advance());
            clock.push([0.5, -0.25]);
            assert_eq!(clock.frame(), [0.5, -0.25]);
        }
    }
    #[test]
    fn reconstructs_both_channels_in_the_original_phase_order() {
        for (period, expected) in [
            (1, &[12.0][..]),
            (2, &[0.0, 6.0]),
            (3, &[0.0, 8.0, 4.0]),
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
    fn smoothing_reuses_the_correct_histories_after_a_rate_change() {
        let mut clock = Interpolator::default();
        let mut state = [0.; 3];
        clock.configure(4.0);
        assert_eq!(clock.smooth(8., &mut state), 1.);
        assert_eq!(state, [2., 4., 8.]);
        clock.configure(2.0);
        assert_eq!(clock.smooth(4., &mut state), 3.);
        assert_eq!(state, [4., 4., 8.]);
    }
}
