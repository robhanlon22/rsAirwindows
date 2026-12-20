//! Keep the original two-point average and its slew detector one
//! design sample apart, including between integer multiples of 44.1 kHz.
pub(crate) use crate::delay::FractionalTap as AverageWindow;

#[derive(Debug, Default)]
pub(crate) struct Averages([f64; 7]);

impl Averages {
    #[inline]
    pub(crate) fn delay(&mut self, input: f64, window: AverageWindow) -> f64 {
        self.0.copy_within(..6, 1);
        self.0[0] = input;
        window.read(|age| self.0[age])
    }

    #[inline]
    pub(crate) fn process(&mut self, input: f64, window: AverageWindow) -> f64 {
        let previous = self.delay(input, window);
        (0.0 + previous + input) * 0.5
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn previous_input_matches_both_orders_of_the_two_sample_sum() {
        let values = [-0.0, 0.0, -0.125, 1e-12, 1.75, f64::from(f32::MAX)];
        for previous in values {
            for input in values {
                let mut bank = Averages::default();
                bank.process(previous, AverageWindow::default());
                let output = bank.process(input, AverageWindow::default());
                for sum in [0. + previous + input, 0. + input + previous] {
                    assert_eq!(output.to_bits(), (sum / 2.).to_bits());
                }
            }
        }
    }

    #[test]
    fn changing_the_lag_reads_contiguous_independent_input_histories() {
        let mut banks = [Averages::default(), Averages::default()];
        for (i, rate) in [44100., 88199., 88200., 176399., 176400., 192000., 48000.]
            .into_iter()
            .cycle()
            .take(99)
            .enumerate()
        {
            let scale = rate / 44100.;
            let tap = AverageWindow::new(scale);
            let ramp = banks[0].process(i as f64, tap);
            let constant = banks[1].process(-0.125, tap);
            if i >= 6 {
                assert!((ramp - (i as f64 - scale * 0.5)).abs() < 1e-12);
                assert!((constant + 0.125).abs() < 1e-15);
            }
        }
    }
}
