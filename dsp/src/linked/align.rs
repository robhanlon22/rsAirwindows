//! Keep the full-band program in time with an interpolated detector.
use super::Sidechain;

/// The analysis ring retains the original signed input. Only detector
/// state follows the fixed control clock, never the output audio.
#[derive(Debug)]
pub struct Aligned<const N: usize, const M: usize, const TRIGGER: bool = false> {
    sidechain: Sidechain<N>,
    values: [[f64; M]; 3],
}
impl<const N: usize, const M: usize, const TRIGGER: bool> Default for Aligned<N, M, TRIGGER> {
    fn default() -> Self {
        Self {
            sidechain: Sidechain::default(),
            values: [[0.; M]; 3],
        }
    }
}
impl<const N: usize, const M: usize, const TRIGGER: bool> Aligned<N, M, TRIGGER> {
    pub fn prepared(c: crate::Preparation) -> Self {
        Self {
            sidechain: Sidechain::prepared(c),
            values: [[0.; M]; 3],
        }
    }
    pub fn reset(&mut self) {
        self.sidechain.reset();
        self.values.fill([0.; M]);
    }

    #[inline]
    pub fn frame(
        &mut self,
        input: [f64; 2],
        rate: f64,
        settings: [f64; N],
        update: impl FnOnce([f64; 2], [f64; N]) -> [f64; M],
    ) -> ([f64; 2], [f64; M]) {
        if let Some((tick, controls)) = self.sidechain.input(input, rate, settings) {
            let level = update(tick, controls);
            if rate == 44100. {
                return (input, level);
            }
            self.values = [level, self.values[0], self.values[1]];
        }
        let (aligned, age) = self.sidechain.clock.aligned();
        let j = age as usize;
        let (a, b) = (self.values[j], self.values[j + 1]);
        // A hard opening must preserve the first transient, even
        // when it falls between two detector ticks.
        let level = std::array::from_fn(|i| {
            if TRIGGER && a[i] == 1. {
                1.
            } else {
                a[i] + (b[i] - a[i]) * age.fract()
            }
        });
        (aligned, level)
    }
}
