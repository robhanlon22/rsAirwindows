//! Level-dependent impulse responses. Each tap mixes a fixed gain with
//! either the magnitude of that delayed sample or a shared envelope.

pub(crate) mod cabinets;
pub(crate) mod consoles;
pub(crate) mod preamp;

/// Base gain and change in gain per unit level, including the polarity of the tap.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Tap(f64, f64);

impl Tap {
    #[inline]
    pub(crate) fn gain(self, level: f64) -> f64 {
        self.0 + self.1 * level
    }
}

/// Newest first. Tap one uses the previous sample, never the input being recorded.
#[derive(Debug)]
pub(crate) struct History<const N: usize>([f64; N]);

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
    pub(crate) fn color(&mut self, input: f64, drive: f64, response: &[Tap]) -> f64 {
        debug_assert!(response.len() <= N);
        let mut output = input;
        for (&delayed, &tap) in self.0.iter().zip(response) {
            output += delayed * tap.gain(delayed.abs());
        }
        self.record(input * drive);
        output
    }

    /// Cabs blends the direct signal separately. Keep the full history even
    /// when the current model is short, since the speaker can change mid-stream.
    #[inline]
    pub(crate) fn speaker(&mut self, input: f64, level: f64, response: &[Tap]) -> f64 {
        debug_assert!(response.len() <= N);
        let mut output = 0.0;
        for (&delayed, &tap) in self.0.iter().zip(response) {
            output += delayed * tap.gain(level);
        }
        self.record(input);
        output
    }
}

#[cfg(test)]
mod tests {
    use super::{History, Tap};

    #[test]
    fn drive_affects_the_recorded_signal_only() {
        let mut history = History::<2>::default();
        let taps = [Tap(1.0, 0.5), Tap(-1.0, 0.25)];
        assert_eq!(history.color(-1.0, 2.0, &taps), -1.0);
        assert_eq!(history.color(0.5, 1.0, &taps), -3.5);
        assert_eq!(history.color(0.0, 1.0, &taps), 1.625);
    }
}
