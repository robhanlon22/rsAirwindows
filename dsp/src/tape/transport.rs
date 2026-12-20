//! Variable-speed read heads for the Flutter and ToTape families.
use crate::{delay::History, noise};
use std::f64::consts::{PI, TAU};

/// Flutter and ToTape6 share a phase, a smoothed speed and the left seed.
/// Their sweep always restarts in the negative half of the sine wave.
#[derive(Debug, Default)]
pub struct LinkedFlutter {
    // The phase stays in the negative half-cycle. Even at 192 kHz,
    // 70 * 192000 / 44100 needs at most frames 304 and 305.
    delay: History<[f64; 2], 512>,
    motion: LinkedMotion,
}

#[derive(Debug)]
pub struct LinkedMotion {
    phase: f64,
    speed: f64,
    target: f64,
}

impl Default for LinkedMotion {
    fn default() -> Self {
        Self {
            phase: PI,
            speed: 0.5,
            target: 0.5,
        }
    }
}

#[derive(Debug)]
pub struct LinkedSettings {
    depth: f64,
    step: f64,
}

impl LinkedSettings {
    pub fn new(control: f32, scale: f64) -> Self {
        // Keep both interpolation taps in range for direct callers too.
        let amount = f64::from(control.clamp(0.0, 1.0)).powf(2.0);
        let scale = scale.clamp(1.0, crate::math::scale(192_000.0));
        Self {
            depth: amount * scale * 70.0,
            step: 0.0024 * amount / scale,
        }
    }
}

impl LinkedMotion {
    #[inline]
    pub fn offset(&mut self, seed: u32, settings: &LinkedSettings) -> f64 {
        let LinkedSettings { depth, step } = *settings;
        let offset = depth + depth * self.speed.powf(2.0) * self.phase.sin();
        self.speed = self.speed * (1.0 - step) + self.target * step;
        self.phase += self.speed * step;
        if self.phase >= TAU {
            self.phase -= PI;
            self.target = flutter_speed(seed);
        }
        offset
    }
}
impl LinkedFlutter {
    pub fn reset(&mut self) {
        self.delay.reset();
        self.motion = LinkedMotion::default();
    }
    #[inline(always)]
    pub fn process(&mut self, input: [f64; 2], seed: u32, settings: &LinkedSettings) -> [f64; 2] {
        let offset = self.motion.offset(seed, settings);
        // The sweep always leaves a following tap, even at maximum
        // depth. Both channels read the same pair of frames.
        self.delay.push(input);
        let whole = offset.floor();
        let fraction = offset - whole;
        let age = whole as usize;
        let a = self.delay.at(age);
        let b = self.delay.at(age + 1);
        std::array::from_fn(|i| a[i] * (1. - fraction) + b[i] * fraction)
    }
}

/// Variable-delay read head. The mono processor uses just the current seed.
/// Stereo chooses between two speeds using the other channel's sweep.
/// The full ring accepts the standalone flutter depth. ToTape7–9 need
/// only 512 frames, including the second tap at the highest direct rate.
#[derive(Debug, Default)]
pub struct Transport<const N: usize = 1000> {
    delay: History<f64, N>,
    motion: Motion,
}

#[derive(Debug)]
pub struct Motion {
    phase: f64,
    speed: f64,
}

impl Default for Motion {
    fn default() -> Self {
        Self {
            phase: PI,
            speed: 0.5,
        }
    }
}

impl Motion {
    #[inline]
    pub fn offset(&mut self, flutter: &Flutter, seed: u32) -> f64 {
        self.advance(flutter, || flutter_speed(seed))
    }
    #[inline]
    fn advance(&mut self, flutter: &Flutter, next_speed: impl FnOnce() -> f64) -> f64 {
        let offset = flutter.depth + flutter.depth * self.phase.sin();
        self.phase += self.speed * flutter.frequency;
        if self.phase > TAU {
            self.phase -= TAU;
            self.speed = next_speed();
        }
        offset
    }
}
impl<const N: usize> Transport<N> {
    pub fn reset(&mut self) {
        self.delay.reset();
        self.motion = Motion::default();
    }
    #[inline]
    fn read(&mut self, input: f64, flutter: &Flutter, next_speed: impl FnOnce() -> f64) -> f64 {
        let offset = self.motion.advance(flutter, next_speed);
        sample(&mut self.delay, input, offset)
    }

    fn stereo_speed(&self, seed: &mut u32) -> f64 {
        let a = flutter_speed(*seed);
        noise::xorshift(seed);
        let b = flutter_speed(*seed);
        let target = (self.motion.phase + self.motion.speed).sin();
        if (a - target).abs() < (b - target).abs() {
            a
        } else {
            b
        }
    }
}

#[inline]
fn sample<const N: usize>(delay: &mut History<f64, N>, input: f64, offset: f64) -> f64 {
    delay.push(input);
    let whole = offset.floor();
    let first = whole as usize;
    let fraction = offset - whole;
    // Do both multiplies even on an integral tap, including signed zero.
    delay.at(first % N) * (1.0 - fraction) + delay.at((first + 1) % N) * fraction
}

fn flutter_speed(seed: u32) -> f64 {
    0.24 + f64::from(seed) / noise::UINT_MAX * 0.74
}

#[derive(Debug)]
pub struct Flutter {
    depth: f64,
    frequency: f64,
}

impl Flutter {
    #[inline]
    pub fn new(depth: f32, speed: f32, scale: f64) -> Self {
        Self {
            depth: (f64::from(depth).powf(6.0) * scale * 50.0).min(498.0),
            frequency: 0.02 * f64::from(speed).powf(3.0) / scale,
        }
    }

    /// Flutter2 keeps recording at zero depth, with an independent speed per head.
    pub fn standalone(depth: f32, speed: f32, scale: f64) -> Self {
        Self {
            depth: (f64::from(depth).powf(4.0) * scale * 90.0).min(498.0),
            frequency: 0.02 * f64::from(speed).powf(3.0) / scale,
        }
    }

    pub fn independent(
        &self,
        heads: &mut [Transport; 2],
        input: [f64; 2],
        noise: &noise::Stereo,
    ) -> [f64; 2] {
        [
            heads[0].read(input[0], self, || flutter_speed(noise.left)),
            heads[1].read(input[1], self, || flutter_speed(noise.right)),
        ]
    }

    /// Both mono tracks use the same phase and the same random sequence.
    /// They never read or mix the other track's samples.
    #[inline]
    pub(super) fn tracks<const C: usize>(
        &self,
        motion: &mut Motion,
        delays: &mut [History<f64, 512>; C],
        input: [f64; C],
        seed: u32,
    ) -> [f64; C] {
        if self.depth == 0.0 {
            for (delay, x) in delays.iter_mut().zip(input) {
                delay.push(x);
            }
            return input;
        }
        let offset = motion.offset(self, seed);
        std::array::from_fn(|ch| sample(&mut delays[ch], input[ch], offset))
    }

    #[inline]
    pub fn mono<const N: usize>(&self, head: &mut Transport<N>, input: f64, seed: u32) -> f64 {
        if self.depth == 0.0 {
            // Stop the modulation clock, but keep the tape moving.
            head.delay.push(input);
            return input;
        }
        head.read(input, self, || flutter_speed(seed))
    }

    #[inline]
    pub fn stereo<const N: usize>(
        &self,
        [left, right]: &mut [Transport<N>; 2],
        input: [f64; 2],
        noise: &mut noise::Stereo,
    ) -> [f64; 2] {
        if self.depth == 0.0 {
            left.delay.push(input[0]);
            right.delay.push(input[1]);
            return input;
        }
        // Right uses the already-advanced phase and speed of the left head.
        let l = left.read(input[0], self, || right.stereo_speed(&mut noise.left));
        let r = right.read(input[1], self, || left.stereo_speed(&mut noise.right));
        [l, r]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transport_interpolates_across_the_ring_and_reuses_storage_on_reset() {
        let mut head = Transport::<512>::default();
        let storage = head.delay.as_slices().0.as_ptr();
        let flutter = Flutter {
            depth: 0.5,
            frequency: 0.0,
        };
        head.motion.phase = 0.0;
        assert_eq!(flutter.mono(&mut head, 1.0, 0), 0.5);
        assert_eq!(flutter.mono(&mut head, 0.25, 0), 0.625);
        head.reset();
        assert_eq!(head.delay.as_slices().0.as_ptr(), storage);
        let (samples, wrapped) = head.delay.as_slices();
        assert!(wrapped.is_empty());
        assert!(samples.iter().all(|&x| x == 0.0));
    }

    #[test]
    fn only_the_head_that_wraps_draws_an_extra_random_value() {
        let mut heads = [Transport::<512>::default(), Transport::default()];
        let mut noise = noise::Stereo::default();
        let mut next_left = noise.left;
        let right = noise.right;
        noise::xorshift(&mut next_left);
        heads[0].motion.phase = TAU;
        Flutter::new(1.0, 1.0, 1.0).stereo(&mut heads, [0.0; 2], &mut noise);
        assert_eq!((noise.left, noise.right), (next_left, right));
    }

    #[test]
    fn zero_depth_records_without_advancing_the_tape_clock_or_noise() {
        let mut heads = [Transport::<512>::default(), Transport::default()];
        let mut noise = noise::Stereo::default();
        let seeds = (noise.left, noise.right);
        let bypass = Flutter::new(0.0, 1.0, 1.0);
        let one = Flutter {
            depth: 1.0,
            frequency: 0.0,
        };
        let stereo = [0.25, -0.5];
        for head in &mut heads {
            head.motion.phase = TAU;
        }
        assert_eq!(bypass.stereo(&mut heads, stereo, &mut noise), stereo);
        assert_eq!(bypass.mono(&mut heads[0], 0.75, noise.left), 0.75);
        assert_eq!((noise.left, noise.right), seeds);
        for head in &mut heads {
            assert_eq!(head.motion.phase, TAU);
            head.motion.phase = 0.0;
        }
        assert_eq!(one.stereo(&mut heads, [0.0; 2], &mut noise), [0.75, -0.5]);
    }

    #[test]
    fn standalone_flutter_advances_at_zero_depth() {
        let mut heads = Default::default();
        let noise = noise::Stereo::default();
        let record = Flutter::standalone(0.0, 1.0, 1.0);
        let input = [0.25, -0.5];
        assert_eq!(record.independent(&mut heads, input, &noise), input);
        let one = Flutter {
            depth: 1.0,
            frequency: 0.0,
        };
        for head in &mut heads {
            assert!(head.motion.phase > PI);
            head.motion.phase = 0.0;
        }
        assert_eq!(one.independent(&mut heads, [0.0; 2], &noise), input);
    }

    #[test]
    fn linked_transport_interpolates_the_oldest_pair_across_wrap() {
        let mut heads = LinkedFlutter::default();
        let mut settings = LinkedSettings::new(1.0, crate::math::scale(192_000.0));
        // Hold the head at the maximum offset while the tape moves.
        settings.step = 0.0;
        let depth = settings.depth;
        assert_eq!(depth.floor(), 304.0);
        for i in 1..=1024 {
            let n = f64::from(i);
            let frame = heads.process([n, -n], 0, &settings);
            let expected = (n - depth).max(0.0);
            assert!((frame[0] - expected).abs() < 1e-12);
            assert!((frame[1] + expected).abs() < 1e-12);
        }
    }

    #[test]
    fn linked_transport_restarts_at_pi_and_clears_both_histories() {
        let mut heads = LinkedFlutter::default();
        let settings = LinkedSettings::new(1.0, 1.0);
        let storage = heads.delay.as_slices().0.as_ptr();
        heads.motion.phase = TAU;
        heads.process([1.0, -1.0], 1, &settings);
        assert!((PI..TAU).contains(&heads.motion.phase));
        heads.reset();
        assert_eq!(
            (heads.motion.phase, heads.motion.target, heads.motion.speed),
            (PI, 0.5, 0.5)
        );
        let (first, second) = heads.delay.as_slices();
        assert!(second.is_empty());
        assert_eq!(first.as_ptr(), storage);
        assert!(first.iter().all(|&frame| frame == [0.; 2]));
    }

    #[test]
    fn deck_histories_match_the_full_length_transport_at_maximum_depth() {
        let mut stereo = [Transport::<512>::default(), Transport::default()];
        let mut full = [Transport::<1000>::default(), Transport::default()];
        let mut tracks = [History::<f64, 512>::default(), History::default()];
        let mut independent = [Transport::<1000>::default(), Transport::default()];
        let mut motion = Motion::default();
        let mut a = noise::Stereo::default();
        let mut b = noise::Stereo::default();
        let mut seed = 123_456_789;
        for t in 0..32_768 {
            let depth = match t % 3072 {
                0..=600 => 0.,
                601..=2500 => 1.,
                _ => 0.69,
            };
            let scale = match (t / 4096) % 3 {
                0 => crate::math::scale(192_000.),
                1 => crate::math::scale(48_000.),
                _ => 1.,
            };
            let flutter = Flutter::new(depth, 1., scale);
            let frame = if t % 23 == 0 {
                [-0., 0.]
            } else {
                [f64::from(t) * 0.03, -f64::from(t) * 0.01]
            };
            let x = flutter.stereo(&mut stereo, frame, &mut a);
            let y = flutter.stereo(&mut full, frame, &mut b);
            assert_eq!(x.map(f64::to_bits), y.map(f64::to_bits));
            assert_eq!((a.left, a.right), (b.left, b.right));
            let x = flutter.tracks(&mut motion, &mut tracks, frame, seed);
            let y = std::array::from_fn(|ch| flutter.mono(&mut independent[ch], frame[ch], seed));
            assert_eq!(x.map(f64::to_bits), y.map(f64::to_bits));
            noise::xorshift(&mut seed);
        }
    }
}
