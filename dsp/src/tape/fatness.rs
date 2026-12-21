//! A sparse tapped filter shared by TapeFat and TapeDelay.
//! Depth counts delayed taps. The current input contributes once more.

const TAPS: [usize; 32] = [
    1, 2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83, 89,
    97, 101, 103, 107, 109, 113, 127,
];
const SCALE: f64 = 8_388_608.0;

/// The control display uses the same tap count as the processor.
#[inline]
pub fn tap_count(depth: f64) -> f64 {
    (depth * 29.0 + 3.0).floor()
}

/// Convert normalized Lean/Ft and Depth once per block.
#[derive(Clone, Copy, Debug)]
pub struct Settings {
    taps: usize,
    balance: f64,
    normalize: bool,
}

impl Settings {
    /// Include the current sample in TapeDelay's feedback divisor.
    #[inline]
    pub fn new(tone: f32, depth: f32) -> Self {
        Self {
            taps: (tap_count(f64::from(depth)) as usize).clamp(3, TAPS.len()),
            balance: f64::from(tone) * 2.0 - 1.0,
            normalize: true,
        }
    }

    /// TapeFat weights the current sample like each of the N delayed
    /// taps, giving a total low-frequency gain of (N + 1) / N.
    #[inline]
    pub fn standalone(tone: f32, depth: f32) -> Self {
        Self {
            normalize: false,
            ..Self::new(tone, depth)
        }
    }
}

/// Keep one distinct slot for each age from zero through 127.
#[derive(Debug)]
pub struct Filter {
    depth: crate::ramp::Crossfade<usize>,
    cursor: usize,
    history: [[i32; 2]; 128],
}

impl Default for Filter {
    fn default() -> Self {
        Self {
            depth: Default::default(),
            cursor: 0,
            history: [[0; 2]; 128],
        }
    }
}

impl Filter {
    pub fn process(&mut self, input: [f64; 2], settings: Settings) -> [f64; 2] {
        let current = input.map(|x| (x * SCALE) as i32);
        let cursor = self.cursor;
        self.history[cursor] = current;
        self.cursor = cursor.checked_sub(1).unwrap_or(self.history.len() - 1);
        // A later tone change still needs every tap recorded at neutral.
        if settings.balance == 0.0 {
            self.depth = Default::default();
            return input;
        }
        // The two heads share one recording. A depth change blends
        // complete fixed-point averages, never positions in a sparse grid.
        let (from, to, amount) = self.depth.advance(settings.taps, 44100.);
        let response = |taps| self.average(cursor, current, taps, settings.normalize);
        let first = response(from);
        let average = if from == to {
            first
        } else {
            crate::math::mix(first, response(to), amount)
        };
        // Lean subtracts the average at unity dry gain. Fat crossfades.
        let dry = 1. - settings.balance.max(0.);
        std::array::from_fn(|i| input[i] * dry + average[i] * settings.balance)
    }

    fn average(&self, cursor: usize, current: [i32; 2], taps: usize, normalize: bool) -> [f64; 2] {
        // At full depth 33 scaled samples can exceed an i32 under drive.
        let mut sum = current.map(i64::from);
        for &offset in &TAPS[..taps] {
            let pair = self.history[(cursor + offset) % self.history.len()];
            for (total, sample) in sum.iter_mut().zip(pair) {
                *total += i64::from(sample);
            }
        }

        // Truncate the signed average in fixed point. Adding a unit to
        // the quotient would feed a DC offset back into TapeDelay.
        let count = taps as i64 + i64::from(normalize);
        sum.map(|x| (x / count) as f64 / SCALE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neutral_tone_records_the_oldest_tap() {
        let mut filter = Filter::default();
        let neutral = Settings::new(0.5, 0.0);
        let impulse = [0.75 + 0.5 / SCALE, -0.5 - 0.5 / SCALE];
        assert_eq!(filter.process(impulse, neutral), impulse);
        for _ in 1..127 {
            assert_eq!(filter.process([0.; 2], neutral), [0.; 2]);
        }
        let expected = impulse.map(|x| ((x * SCALE).trunc() / 33.).trunc() / SCALE);
        assert_eq!(filter.process([0.; 2], Settings::new(1., 1.)), expected);
    }

    #[test]
    fn each_delayed_sample_arrives_once_even_across_wrap() {
        for taps in 3..=TAPS.len() {
            // Exercise the host control too. Only the upper endpoint
            // selects all 32 taps.
            let depth = ((taps as f32 - 2.5) / 29.).min(1.);
            let settings = Settings::new(1., depth);
            assert_eq!(settings.taps, taps);
            let amplitude = (SCALE / (taps + 1) as f64).trunc() / SCALE;
            for cursor in [0, 1, 64, 126, 127] {
                let mut filter = Filter {
                    cursor,
                    ..Filter::default()
                };
                for age in 0..=256 {
                    let frame = if age == 0 { [1.0, -1.0] } else { [0.0; 2] };
                    let expected = if age == 0 || TAPS[..taps].contains(&age) {
                        [amplitude, -amplitude]
                    } else {
                        [0.0; 2]
                    };
                    assert_eq!(
                        filter.process(frame, settings),
                        expected,
                        "taps {taps}, cursor {cursor}, age {age}"
                    );
                }
            }
        }
    }

    #[test]
    fn full_depth_preserves_dc_at_high_drive_and_lean_removes_it() {
        let fat = Settings::new(1.0, 1.0);
        let lean = Settings::new(0.0, 1.0);
        assert_eq!(fat.taps, 32);
        assert_eq!(Settings::new(1.0, 0.0).taps, 3);
        for level in [0.0, 0.25, 8.0, 16.0] {
            let mut filter = Filter::default();
            let input = [level, -level];
            for _ in 0..127 {
                filter.process(input, fat);
            }
            assert_eq!(filter.process(input, fat), input);
            assert_eq!(filter.process(input, lean), [0.0; 2]);
        }
    }
}
