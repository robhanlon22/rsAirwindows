//! Per-instance noise generators, denormal suppression and output dithering.
//! The sequence of random draws is part of each processor's sound.

/// The same two quantization settings are used by the dither processors.
pub const RESOLUTIONS: crate::Menu = crate::Menu::new(&["CD 16", "HD 24"]);

/// Stereo state shared by the standard paths. Specialized effects also draw
/// from the individual channels for modulation or noise shaping.
#[derive(Debug)]
pub struct Stereo {
    pub left: u32,
    pub right: u32,
}

impl Default for Stereo {
    fn default() -> Self {
        Self {
            left: 123_456_789,
            right: 987_654_321,
        }
    }
}

impl Stereo {
    #[inline]
    pub fn input(&self, left: f64, right: f64) -> [f64; 2] {
        [denormal(left, self.left), denormal(right, self.right)]
    }

    /// High-gain stages can amplify the usual denormal guard to audible levels.
    /// Keep the same random sequence, with a floor well above f64 subnormals.
    #[inline]
    pub fn high_gain_input(&self, left: f64, right: f64) -> [f64; 2] {
        let guard = |sample: f64, seed: u32| {
            if sample.abs() < DENORMAL_THRESHOLD {
                f64::from(seed) * 1.18e-37
            } else {
                sample
            }
        };
        [guard(left, self.left), guard(right, self.right)]
    }

    // Both host precisions advance the generators, even when no noise is added.
    #[inline]
    pub fn advance(&mut self) {
        xorshift(&mut self.left);
        xorshift(&mut self.right);
    }

    #[inline]
    pub fn output(&mut self, frame: [f64; 2], precision: crate::Precision) -> [f64; 2] {
        self.advance();
        self.finish(frame, precision, 5.5e-36)
    }

    #[inline]
    pub fn output_decorrelated(
        &mut self,
        frame: [f64; 2],
        precision: crate::Precision,
    ) -> [f64; 2] {
        self.advance();
        decorrelate(self.left, &mut self.right);
        self.finish(frame, precision, 3.553e-44)
    }

    #[inline]
    fn finish(&self, mut frame: [f64; 2], precision: crate::Precision, weight: f64) -> [f64; 2] {
        if precision.is_single() {
            dither(&mut frame[0], self.left, weight);
            dither(&mut frame[1], self.right, weight);
        }
        frame
    }
}

/// Base-two exponent as in frexp, including subnormal numbers.
pub fn exponent(sample: f64) -> i32 {
    let bits = sample.abs().to_bits();
    match (bits >> 52) as i32 {
        0 if bits == 0 => 0,
        0 => -1010 - bits.leading_zeros() as i32,
        biased => biased - 1022,
    }
}

/// Park–Miller unit state. No locks or shared process-wide PRNG.
#[derive(Debug)]
pub struct Random(u64);

impl Default for Random {
    fn default() -> Self {
        Self::new()
    }
}

impl Random {
    pub fn new() -> Self {
        Self(1)
    }
    pub fn next_int(&mut self) -> i32 {
        self.0 = (self.0 * 16807) % 2147483647;
        self.0 as i32
    }
}

pub const UINT_MAX: f64 = u32::MAX as f64;

#[inline]
pub fn xorshift(state: &mut u32) {
    *state ^= *state << 13;
    *state ^= *state >> 17;
    *state ^= *state << 5;
}

/// Compare unsigned seeds on a ring. Subtraction wraps across the origin.
#[inline]
pub fn decorrelate(left: u32, right: &mut u32) {
    if left.wrapping_sub(*right) < (1 << 30) || right.wrapping_sub(left) < (1 << 30) {
        xorshift(right);
    }
}

/// Noise at the exponent of the value about to be rounded to a 32-bit host
/// sample. The two dither weights come from different Airwindows generations.
#[inline]
pub fn dither(x: &mut f64, seed: u32, weight: f64) {
    let e = exponent(f64::from(*x as f32));
    *x += (f64::from(seed) - f64::from(i32::MAX)) * weight * (2.0_f64).powi(e + 62);
}

pub const DENORMAL_THRESHOLD: f64 = 1.18e-23;

/// Keep silence exact when even a tiny excitation can trigger an oscillator.
#[inline]
pub fn flush_tiny(sample: f64) -> f64 {
    if sample.abs() < DENORMAL_THRESHOLD {
        0.0
    } else {
        sample
    }
}

/// The original denormal guard uses the pre-shift random state.
#[inline]
pub fn denormal(sample: f64, seed: u32) -> f64 {
    if sample.abs() < DENORMAL_THRESHOLD {
        f64::from(seed) * 1.18e-17
    } else {
        sample
    }
}

/// The earlier Airwindows residue sequence. Keep the two scale operations
/// separate and preserve the signed 32-bit wrap at each squaring step.
pub fn residue(input: f64, source: &mut i32) -> f64 {
    *source = *source % 1_700_021 + 1;
    let mut residue = *source;
    for modulus in [170_003, 17_011, 1_709, 173, 17] {
        residue = residue.wrapping_mul(residue) % modulus;
    }
    let noise = f64::from(residue) * 1e-8 * 1e-8;
    let sample = input + noise;
    if sample.abs() < 1.2e-38 {
        sample - noise
    } else {
        sample
    }
}

/// The random walks alternate direction every sample. At irregular intervals
/// their direction is reset toward zero, using a shared quadratic sequence.
#[derive(Debug)]
pub struct WalkClock {
    position: i32,
    remaining: i32,
}
impl Default for WalkClock {
    fn default() -> Self {
        Self {
            position: 99_999_999,
            remaining: 0,
        }
    }
}
impl WalkClock {
    pub fn tick(&mut self, moduli: &[i32]) -> bool {
        self.remaining = self.remaining.wrapping_sub(1);
        if self.remaining >= 0 {
            return false;
        }
        self.position = self.position.wrapping_add(1);
        self.remaining = self.position;
        for &modulus in moduli {
            self.remaining = self.remaining.wrapping_mul(self.remaining) % modulus;
        }
        true
    }
}

#[derive(Debug, Default)]
pub struct Walk {
    level: f64,
    positive: bool,
    pub filters: [f64; 2],
    history: [f64; 10],
}
impl Walk {
    pub fn clear(&mut self) {
        self.level = 0.0;
        self.filters.fill(0.0);
        self.history.fill(0.0);
    }
    pub fn reverse(&mut self) {
        self.positive = !self.positive;
    }
    pub fn step(&mut self, seed: u32, turn: bool, cutoff: f64, lane: usize) -> f64 {
        if turn {
            self.positive = self.level < 0.0;
        }
        let draw = f64::from(seed) / UINT_MAX;
        self.level += if self.positive { draw } else { -draw };
        self.filters[lane] = crate::math::one_pole(self.filters[lane], self.level, cutoff);
        self.filters[lane]
    }
    pub fn smooth(&mut self, x: f64, weights: &[f64; 10]) -> f64 {
        self.history.rotate_right(1);
        self.history[0] = x;
        self.history
            .iter()
            .zip(weights)
            .map(|(sample, weight)| sample * weight)
            .sum()
    }
}

pub fn smoothing_weights(width: f64) -> [f64; 10] {
    crate::vinyl::weights(width * 9.0 + 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn denormal_guard_reads_before_advancing_and_dither_reads_after() {
        let mut noise = Stereo::default();
        let (mut left, mut right) = (noise.left, noise.right);
        assert_eq!(
            noise.input(0.0, 0.0),
            [f64::from(left) * 1.18e-17, f64::from(right) * 1.18e-17]
        );
        let frame = [0.25, -0.125];
        for precision in [crate::Precision::Double, crate::Precision::Single] {
            xorshift(&mut left);
            xorshift(&mut right);
            let mut expected = frame;
            if precision.is_single() {
                dither(&mut expected[0], left, 5.5e-36);
                dither(&mut expected[1], right, 5.5e-36);
            }
            assert_eq!(noise.output(frame, precision), expected);
            assert_eq!((noise.left, noise.right), (left, right));
        }
    }

    #[test]
    fn only_the_decorrelated_path_separates_identical_seeds() {
        let mut noise = Stereo { left: 1, right: 1 };
        noise.output([0.0; 2], crate::Precision::Double);
        assert_eq!(noise.left, noise.right);
        noise.output_decorrelated([0.0; 2], crate::Precision::Double);
        assert_ne!(noise.left, noise.right);
    }
}
