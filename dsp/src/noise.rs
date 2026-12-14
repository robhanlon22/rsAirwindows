//! Per-instance noise generators, denormal suppression and output dithering.
//! The sequence of random draws is part of each processor's sound.

/// The same two quantization settings are used by the dither processors.
pub(crate) const RESOLUTIONS: crate::Menu = crate::Menu::new(&["CD 16", "HD 24"]);

/// Stereo state shared by the standard paths. Specialized effects also draw
/// from the individual channels for modulation or noise shaping.
#[derive(Debug)]
pub(crate) struct Stereo {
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
    pub(crate) fn input(&self, left: f64, right: f64) -> [f64; 2] {
        [denormal(left, self.left), denormal(right, self.right)]
    }

    // Both host precisions advance the generators, even when no noise is added.
    #[inline]
    fn advance(&mut self) {
        xorshift(&mut self.left);
        xorshift(&mut self.right);
    }

    #[inline]
    pub(crate) fn output(&mut self, frame: [f64; 2], precision: crate::Precision) -> [f64; 2] {
        self.advance();
        self.finish(frame, precision, 5.5e-36)
    }

    #[inline]
    pub(crate) fn output_decorrelated(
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
pub(crate) fn exponent(sample: f64) -> i32 {
    let bits = sample.abs().to_bits();
    match (bits >> 52) as i32 {
        0 if bits == 0 => 0,
        0 => -1010 - bits.leading_zeros() as i32,
        biased => biased - 1022,
    }
}

/// Park–Miller unit state. No locks or shared process-wide PRNG.
#[derive(Debug)]
pub(crate) struct Random(u64);

impl Random {
    pub(crate) fn new() -> Self {
        Self(1)
    }
    pub(crate) fn next_int(&mut self) -> i32 {
        self.0 = (self.0 * 16807) % 2147483647;
        self.0 as i32
    }
}

pub(crate) const UINT_MAX: f64 = u32::MAX as f64;

#[inline]
pub(crate) fn xorshift(state: &mut u32) {
    *state ^= *state << 13;
    *state ^= *state >> 17;
    *state ^= *state << 5;
}

/// Compare unsigned seeds on a ring. Subtraction wraps across the origin.
#[inline]
pub(crate) fn decorrelate(left: u32, right: &mut u32) {
    if left.wrapping_sub(*right) < (1 << 30) || right.wrapping_sub(left) < (1 << 30) {
        xorshift(right);
    }
}

/// Noise at the exponent of the value about to be rounded to a 32-bit host
/// sample. The two dither weights come from different Airwindows generations.
#[inline]
pub(crate) fn dither(x: &mut f64, seed: u32, weight: f64) {
    let e = exponent(f64::from(*x as f32));
    *x += (f64::from(seed) - f64::from(i32::MAX)) * weight * (2.0_f64).powi(e + 62);
}

/// The original denormal guard uses the pre-shift random state.
#[inline]
pub(crate) fn denormal(sample: f64, seed: u32) -> f64 {
    if sample.abs() < 1.18e-23 {
        f64::from(seed) * 1.18e-17
    } else {
        sample
    }
}

/// The earlier Airwindows residue sequence. Keep the two scale operations
/// separate and preserve the signed 32-bit wrap at each squaring step.
pub(crate) fn residue(input: f64, source: &mut i32) -> f64 {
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
