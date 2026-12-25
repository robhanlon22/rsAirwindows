//! Per-instance noise generators, denormal suppression and output dithering.
//! The sequence of random draws is part of each processor's sound.

// Kernels construct their random streams at preparation, at reset, and in
// some cases on the first render at a new rate. Scope the *policy* to the
// synchronous call. No random state lives here. Const TLS needs neither a
// lazy initializer nor a destructor. Native builds compile this out.
#[cfg(feature = "direct")]
std::thread_local! {
    static CLEAN: std::cell::Cell<Option<u32>> = const { std::cell::Cell::new(None) };
}

#[cfg(feature = "direct")]
pub(crate) fn clean<T>(seed: u32, render: impl FnOnce() -> T) -> T {
    struct Restore(Option<u32>);
    impl Drop for Restore {
        fn drop(&mut self) {
            CLEAN.set(self.0);
        }
    }
    let _restore = Restore(CLEAN.replace(Some(seed)));
    render()
}

#[cfg(not(feature = "direct"))]
pub(crate) fn clean<T>(_: u32, render: impl FnOnce() -> T) -> T {
    render()
}

#[inline]
fn policy() -> Option<u32> {
    #[cfg(feature = "direct")]
    {
        CLEAN.get()
    }
    #[cfg(not(feature = "direct"))]
    {
        None
    }
}

/// Whether to apply the plug-in's incidental input floor and output dither.
#[inline]
pub fn host_noise() -> bool {
    policy().is_none()
}

/// Initial position for processors using a quadratic residue sequence
/// as a sound source. A zero seed keeps the original starting position.
pub fn sequence_start(default: i32) -> i32 {
    policy().filter(|&s| s != 0).map_or(default, |s| s as i32)
}

/// The same two quantization settings are used by the dither processors.
pub const RESOLUTIONS: crate::Menu = crate::Menu::new(&["16-bit", "24-bit"]);

/// Stereo state shared by the standard paths. Specialized effects also draw
/// from the individual channels for modulation or noise shaping.
#[derive(Debug, Clone)]
pub struct Stereo {
    pub left: u32,
    pub right: u32,
}

impl Default for Stereo {
    fn default() -> Self {
        Self::with_defaults(123_456_789, 987_654_321)
    }
}

/// Retain the exact dry value for valid audio, including zero. The wet
/// path may add its own denormal floor after this input check.
#[inline]
pub fn float_history_sample(sample: f64) -> f64 {
    if sample.abs() <= f64::from(f32::MAX) / 65536.0 {
        sample
    } else {
        0.0
    }
}

impl Stereo {
    /// Zero selects the original pair. Keep both xorshifts out of the
    /// absorbing zero state and start the two streams apart on the ring.
    pub fn with_defaults(left: u32, right: u32) -> Self {
        if let Some(seed) = policy().filter(|&s| s != 0) {
            Self {
                left: seed,
                right: (seed ^ 0x8000_0000).max(1),
            }
        } else {
            Self { left, right }
        }
    }

    #[inline]
    pub fn input(&self, left: f64, right: f64) -> [f64; 2] {
        [denormal(left, self.left), denormal(right, self.right)]
    }

    /// Admit audio to a single-precision feedback network on either host path.
    /// Leave 16 bits of headroom for unscaled sums and recirculation. Four
    /// successive four-lane reflections alone can sum 256 contributions.
    /// Reject a bad sample before it can poison the delay, one channel at a time.
    #[inline]
    pub fn float_history_input(&self, left: f64, right: f64) -> [f64; 2] {
        self.input(float_history_sample(left), float_history_sample(right))
    }

    /// High-gain stages can amplify the usual denormal guard to audible levels.
    /// Keep the same random sequence, with a floor well above f64 subnormals.
    #[inline]
    pub fn high_gain_input(&self, left: f64, right: f64) -> [f64; 2] {
        [
            high_gain_denormal(left, self.left),
            high_gain_denormal(right, self.right),
        ]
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

    /// Advance both generators and separate nearby states without adding dither.
    #[inline]
    pub fn advance_decorrelated(&mut self) {
        self.advance();
        decorrelate(self.left, &mut self.right);
    }

    #[inline]
    pub fn output_decorrelated(
        &mut self,
        frame: [f64; 2],
        precision: crate::Precision,
    ) -> [f64; 2] {
        self.advance_decorrelated();
        self.finish(frame, precision, 3.553e-44)
    }

    /// Some processors also dither double-precision hosts.
    #[inline]
    pub fn dither_both(
        &mut self,
        [left, right]: [f64; 2],
        precision: crate::Precision,
    ) -> [f64; 2] {
        self.advance();
        [
            dither_at_precision(left, self.left, precision),
            dither_at_precision(right, self.right, precision),
        ]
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
        // Map zero to the original state (1) and keep every state in
        // the Park–Miller period, including seeds above i32::MAX.
        Self(1 + u64::from(policy().unwrap_or(0)) % 2_147_483_646)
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

// The smallest nonzero f64 has frexp exponent -1073. Adding 62
// always gives a normal power of two, so only the upper end can overflow.
#[inline]
fn dither_scale(sample: f64) -> f64 {
    let shift = exponent(sample) + 62;
    // frexp returns exponent zero for a silent sample. Treating that
    // as a unit-scale signal makes a closed gate louder as it decays.
    if sample == 0.0 || shift > 1023 {
        return 0.0;
    }
    f64::from_bits(((shift + 1023) as u64) << 52)
}

/// Do not add noise at the last representable float or beyond it. Even
/// a small positive draw can otherwise turn the largest float into infinity.
#[inline]
pub fn float_dither_scale(sample: f64) -> f64 {
    let rounded = (sample as f32).abs();
    if rounded > 0. && rounded < f32::MAX {
        // Every nonzero f32, even a subnormal, converts to a normal f64.
        // Retain its exponent and add 63 (one for frexp, 62 for dither).
        let exponent = f64::from(rounded).to_bits() & f64::INFINITY.to_bits();
        f64::from_bits(exponent + (63_u64 << 52))
    } else {
        0.0
    }
}

/// Apply dither at the actual host precision with an already advanced seed.
#[inline]
pub(crate) fn dither_at_precision(mut sample: f64, seed: u32, precision: crate::Precision) -> f64 {
    if !host_noise() {
        return sample;
    }
    if precision.is_single() {
        dither(&mut sample, seed, 5.5e-36);
    } else {
        sample += (f64::from(seed) - f64::from(i32::MAX)) * 1.1e-44 * dither_scale(sample);
    }
    sample
}

/// Noise at the exponent of the value about to be rounded to a 32-bit host
/// sample. The two dither weights come from different Airwindows generations.
#[inline]
pub fn dither(x: &mut f64, seed: u32, weight: f64) {
    if host_noise() {
        *x += (f64::from(seed) - f64::from(i32::MAX)) * weight * float_dither_scale(*x);
    }
}

/// Input magnitude below which the noise guard replaces a sample.
/// This includes normal floating-point values as well as subnormals.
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
    if sample.abs() < DENORMAL_THRESHOLD && host_noise() {
        f64::from(seed) * 1.18e-17
    } else {
        sample
    }
}

// Smallest nonzero contribution from a high-gain guard (seed == 1).
pub(crate) const HIGH_GAIN_FLOOR: f64 = 1.18e-37;

/// Use a lower noise floor before a stage with extreme gain.
/// Read the same seed as the standard guard, without advancing it.
#[inline]
pub fn high_gain_denormal(sample: f64, seed: u32) -> f64 {
    if sample.abs() < DENORMAL_THRESHOLD && host_noise() {
        f64::from(seed) * HIGH_GAIN_FLOOR
    } else {
        sample
    }
}

/// The earlier Airwindows residue sequence. Keep the two scale operations
/// separate and preserve the signed 32-bit wrap at each squaring step.
pub fn residue(input: f64, source: &mut i32) -> f64 {
    if !host_noise() {
        return input;
    }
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
#[derive(Debug, Clone)]
pub struct WalkClock {
    position: i32,
    remaining: i32,
}
impl Default for WalkClock {
    fn default() -> Self {
        Self {
            position: sequence_start(99_999_999),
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

#[derive(Debug, Default, Clone)]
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
        // The envelope modulates this coefficient even at a fixed setting.
        // Retain its slow response to quiet audio. A closed filter still drains.
        let feedback = 1.0 - cutoff;
        let previous = self.filters[lane];
        self.filters[lane] = if feedback == 1.0 {
            crate::math::release(previous)
        } else {
            previous * feedback + self.level * cutoff
        };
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

    #[cfg(feature = "direct")]
    #[test]
    fn clean_policy_is_scoped_and_excludes_both_host_precisions() {
        let original = Stereo::default();
        assert_ne!(original.input(0., 0.), [0.; 2]);
        clean(0x8000_0000, || {
            let mut pair = Stereo::default();
            assert_eq!(pair.left, 0x8000_0000);
            assert_ne!(pair.right, 0);
            assert_eq!(pair.input(0., -1e-80), [0., -1e-80]);
            assert_eq!(pair.high_gain_input(-1e-80, 0.), [-1e-80, 0.]);
            assert_eq!(residue(0., &mut 123), 0.);
            for precision in [crate::Precision::Single, crate::Precision::Double] {
                let input = [0.4, -0.9];
                assert_eq!(pair.dither_both(input, precision), input);
            }
            // Nested rendering and unwinding restore the outer policy.
            assert_eq!(clean(7, || Stereo::default().left), 7);
            let nested = std::panic::catch_unwind(|| clean(7, || panic!("abort nested render")));
            assert!(nested.is_err());
            assert_eq!(Stereo::default().left, 0x8000_0000);
            let other = std::thread::spawn(Stereo::default).join().expect("worker");
            assert_eq!(other.input(0., 0.), original.input(0., 0.));
        });
        assert_eq!(Stereo::default().input(0., 0.), original.input(0., 0.));
        let draw = |seed| clean(seed, || Random::new().next_int());
        assert_eq!(draw(0), Random::new().next_int());
        assert_ne!(draw(0), draw(1));
        assert!(draw(u32::MAX) > 0);
    }

    #[test]
    fn history_headroom_is_checked_per_channel_before_denormal_protection() {
        let noise = Stereo::default();
        let edge = f64::from(f32::MAX) / 65536.;
        assert_eq!(noise.float_history_input(edge, -edge), [edge, -edge]);
        assert_eq!(
            noise.float_history_input(edge * 2., -0.25),
            noise.input(0., -0.25)
        );
        assert_eq!(
            noise.float_history_input(0.5, -edge * 2.),
            noise.input(0.5, 0.)
        );
    }

    #[test]
    fn power_of_two_dither_tracks_normal_and_subnormal_exponents() {
        for biased in 0..=254u32 {
            for fraction in [0, 1, 0x123456, 0x7ffffe, 0x7fffff] {
                let x = f64::from(f32::from_bits((biased << 23) | fraction));
                let scale = if x == 0. || x == f64::from(f32::MAX) {
                    0.0
                } else {
                    2.0_f64.powi(exponent(x) + 62)
                };
                assert_eq!(float_dither_scale(x), scale);
                assert_eq!(float_dither_scale(-x), scale);
            }
        }
        for x in [f64::from_bits(1), f64::MIN_POSITIVE, 0.125, 1., 1e200] {
            assert_eq!(dither_scale(x), 2.0_f64.powf(f64::from(exponent(x) + 62)));
        }
        assert_eq!(dither_scale(f64::MAX), 0.);
        assert_eq!(float_dither_scale(f64::MAX), 0.);
    }

    #[test]
    fn output_dither_preserves_zero_and_the_next_random_draw() {
        let tiny = f64::from(f32::from_bits(1)) * 0.25;
        for x in [0., -0., tiny, -tiny] {
            assert_eq!(float_dither_scale(x), 0.);
            let mut y = x;
            dither(&mut y, 123_456_789, 5.5e-36);
            assert_eq!(x, y);
        }
        for precision in [crate::Precision::Single, crate::Precision::Double] {
            let mut actual = Stereo::default();
            let mut reference = Stereo::default();
            for _ in 0..4096 {
                assert_eq!(actual.dither_both([0.; 2], precision), [0.; 2]);
                reference.advance();
            }
            let probe = [0.125, -0.25];
            assert_eq!(
                actual.dither_both(probe, precision),
                reference.dither_both(probe, precision)
            );
        }
    }

    #[test]
    fn an_oversized_double_still_advances_the_random_sequence() {
        let mut noise = Stereo::default();
        let mut reference = Stereo::default();
        let large = f64::from(f32::MAX) * 16.;
        let x = noise.output([large, -large], crate::Precision::Single);
        assert_eq!(x, [large, -large]);
        reference.advance();
        assert_eq!([noise.left, noise.right], [reference.left, reference.right]);
    }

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
