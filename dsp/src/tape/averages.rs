//! Largest-first moving averages in the tape stages and console outputs.

/// At 44.1–192 kHz, `floor(2 * rate / 44_100)` enables only the
/// two-, four- and eight-sample windows.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Width {
    #[default]
    Two,
    Four,
    Eight,
}

/// Advance once per frame, even when several channels and stages
/// share the same cursor. Clearing a single history leaves it in phase.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct AverageWindow {
    position: usize,
    width: Width,
}

impl AverageWindow {
    pub(crate) fn prepare<'a>(
        &mut self,
        scale: f64,
        banks: impl IntoIterator<Item = &'a mut Averages>,
    ) {
        let next = if scale >= 4. {
            Width::Eight
        } else if scale >= 2. {
            Width::Four
        } else {
            Width::Two
        };

        if next > self.width {
            let last = self.position.wrapping_sub(1);
            for bank in banks {
                // Extend the last input of the widest active window.
                // Newly enabled stages preserve DC without recalling old audio.
                let input = if self.width == Width::Two {
                    let input = bank.previous;
                    bank.four.fill(input);
                    input
                } else {
                    bank.four[last % 4]
                };
                if next == Width::Eight {
                    bank.eight.fill(input);
                }
            }
        }
        self.width = next;
    }

    #[inline]
    pub(crate) fn advance(&mut self) -> Self {
        let current = *self;
        self.position = (self.position + 1) % 8;
        current
    }
}

#[derive(Debug, Default)]
pub(crate) struct Averages {
    eight: [f64; 8],
    four: [f64; 4],
    previous: f64,
}

impl Averages {
    // Duplicating these sums at each call site slows the stereo paths
    // at 192 kHz on Apple Silicon. Keep one copy in the hot loop.
    #[inline(never)]
    pub(crate) fn process(&mut self, mut input: f64, window: AverageWindow) -> f64 {
        if window.width == Width::Eight {
            input = average(&mut self.eight, window.position, input);
        }
        if window.width >= Width::Four {
            input = average(&mut self.four, window.position, input);
        }
        // The two-sample stage is always active. Only its previous
        // input needs to survive. Match fold(0.0, ...) at signed zero.
        let previous = std::mem::replace(&mut self.previous, input);
        (0.0 + previous + input) * 0.5
    }
}

#[inline]
fn average<const N: usize>(history: &mut [f64; N], position: usize, sample: f64) -> f64 {
    history[position % N] = sample;
    // Preserve the addition order even when the cursor wraps.
    history.iter().copied().fold(0.0, |sum, x| sum + x) / N as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_boundaries_follow_twice_the_rate_ratio() {
        let mut window = AverageWindow::default();
        for (rate, width) in [
            (44_100., Width::Two),
            (88_199., Width::Two),
            (88_200., Width::Four),
            (176_399., Width::Four),
            (176_400., Width::Eight),
            (192_000., Width::Eight),
        ] {
            window.prepare(crate::math::scale(rate), []);
            assert_eq!(window.width, width, "{rate}");
        }
    }

    #[test]
    fn previous_input_matches_both_orders_of_the_two_sample_sum() {
        let values = [-0.0, 0.0, -0.125, 1e-12, 1.75, f64::from(f32::MAX)];
        for previous in values {
            for input in values {
                for position in [0, 1] {
                    let mut window = AverageWindow {
                        position,
                        ..AverageWindow::default()
                    };
                    let mut bank = Averages::default();
                    let mut pair = [0.0; 2];
                    for sample in [previous, input] {
                        let now = window.advance();
                        let expected = average(&mut pair, now.position, sample);
                        assert_eq!(bank.process(sample, now).to_bits(), expected.to_bits());
                    }
                }
            }
        }
    }

    #[test]
    fn widening_preserves_dc_and_keeps_independent_histories() {
        for scale in [1., 2.] {
            for length in 16..24 {
                let mut window = AverageWindow::default();
                let mut banks = [Averages::default(), Averages::default()];
                window.prepare(4., &mut banks);
                for _ in 0..16 {
                    let current = window.advance();
                    for bank in &mut banks {
                        bank.process(1., current);
                    }
                }
                window.prepare(scale, &mut banks);
                let input = [0., -0.125];
                for _ in 0..length {
                    let current = window.advance();
                    for (bank, x) in banks.iter_mut().zip(input) {
                        bank.process(x, current);
                    }
                }
                for scale in [4., 1., 2., 4.] {
                    window.prepare(scale, &mut banks);
                    for _ in 0..16 {
                        let current = window.advance();
                        for (bank, x) in banks.iter_mut().zip(input) {
                            assert_eq!(bank.process(x, current), x);
                        }
                    }
                }
            }
        }
    }
}
