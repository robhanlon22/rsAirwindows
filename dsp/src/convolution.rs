//! Level-dependent impulse responses. Each tap mixes a fixed gain with
//! either the magnitude of that delayed sample or a shared envelope.

pub mod cabinets;
pub mod consoles;
pub mod preamp;

/// Base gain and change in gain per unit level, including the polarity of the tap.
#[derive(Debug, Clone, Copy)]
pub struct Tap(f64, f64);

impl Tap {
    #[inline]
    pub fn gain(self, level: f64) -> f64 {
        self.0 + self.1 * level
    }
}

/// Newest first. Tap one uses the previous sample, never the input being recorded.
#[derive(Debug)]
pub struct History<const N: usize>([f64; N]);

impl<const N: usize> Default for History<N> {
    fn default() -> Self {
        Self([0.0; N])
    }
}

impl<const N: usize> History<N> {
    #[inline]
    fn record(&mut self, input: f64) {
        self.0.copy_within(..N - 1, 1);
        self.0[0] = input;
    }

    /// Amp and preamp models add the taps to the direct signal in delay order.
    #[inline]
    pub fn color(&mut self, input: f64, drive: f64, response: &[Tap]) -> f64 {
        debug_assert!(response.len() <= N);
        let mut output = input;
        for (&delayed, &tap) in self.0.iter().zip(response) {
            output += delayed * tap.gain(delayed.abs());
        }
        self.record(input * drive);
        output
    }
}

/// A shared stereo tap sequence with independent sample levels.
/// Frames run newest first, starting one cabinet frame behind the input.
#[derive(Debug)]
pub struct StereoHistory<const N: usize> {
    frames: [[[f64; 2]; N]; 2],
    newest: usize,
}
impl<const N: usize> Default for StereoHistory<N> {
    fn default() -> Self {
        const { assert!(N > 0) }
        Self {
            frames: [[[0.; 2]; N]; 2],
            newest: 0,
        }
    }
}
impl<const N: usize> StereoHistory<N> {
    /// The amps include the direct signal and use each tap's own magnitude.
    #[inline]
    pub fn color(&mut self, input: [f64; 2], response: &[Tap]) -> [f64; 2] {
        self.accumulate(input, response, input, |frame| frame.map(f64::abs))
    }
    /// Cabs sums only the delayed taps, all driven by the same envelope.
    #[inline]
    pub fn convolve(&mut self, input: [f64; 2], level: [f64; 2], response: &[Tap]) -> [f64; 2] {
        self.accumulate(input, response, [0.; 2], |_| level)
    }
    #[inline]
    fn accumulate(
        &mut self,
        input: [f64; 2],
        response: &[Tap],
        mut output: [f64; 2],
        levels: impl Fn([f64; 2]) -> [f64; 2],
    ) -> [f64; 2] {
        debug_assert!(response.len() <= N);
        let history = &self.frames.as_flattened()[self.newest..];
        for (&frame, &tap) in history.iter().zip(response) {
            let level = levels(frame);
            output[0] += frame[0] * tap.gain(level[0]);
            output[1] += frame[1] * tap.gain(level[1]);
        }
        // Mirror the frame to keep the next dot product contiguous across wrap.
        self.newest = self.newest.checked_sub(1).unwrap_or(N - 1);
        self.frames[0][self.newest] = input;
        self.frames[1][self.newest] = input;
        output
    }
}

#[cfg(test)]
mod tests {
    use super::{History, StereoHistory, Tap};

    #[test]
    fn stereo_taps_follow_each_channel_in_order_across_wrap_and_response_changes() {
        const N: usize = super::cabinets::LARGE_COMBO.len();
        let response = super::cabinets::LARGE_COMBO;
        let mut stereo = StereoHistory::<N>::default();
        let mut mono: [History<N>; 2] = Default::default();
        for frame in 0..4 * N {
            let input = [
                (frame as f64 * 0.13).sin(),
                (frame as f64 * 0.17).cos() * 0.25,
            ];
            let taps = &response[..[N, 0, 3, N - 1][frame % 4]];
            let expected = std::array::from_fn(|i| mono[i].color(input[i], 1., taps));
            assert_eq!(stereo.color(input, taps), expected, "frame {frame}");
        }
    }

    #[test]
    fn drive_affects_the_recorded_signal_only() {
        let mut history = History::<2>::default();
        let taps = [Tap(1.0, 0.5), Tap(-1.0, 0.25)];
        assert_eq!(history.color(-1.0, 2.0, &taps), -1.0);
        assert_eq!(history.color(0.5, 1.0, &taps), -3.5);
        assert_eq!(history.color(0.0, 1.0, &taps), 1.625);
    }
}
