//! Variable-speed read heads for the Flutter and ToTape families.
use crate::noise;
use std::f64::consts::{PI, TAU};

/// The write slot is delay zero. Positive offsets reach back through history
/// and either interpolation tap can cross the end of the ring.
#[derive(Debug)]
struct Delay<const N: usize> {
    samples: Box<[f64]>,
    cursor: usize,
}

impl<const N: usize> Default for Delay<N> {
    fn default() -> Self {
        Self {
            samples: vec![0.0; N].into_boxed_slice(),
            cursor: 0,
        }
    }
}

impl<const N: usize> Delay<N> {
    fn reset(&mut self) {
        self.samples.fill(0.0);
        self.cursor = 0;
    }

    fn push(&mut self, input: f64) {
        self.samples[self.cursor] = input;
        self.cursor = if self.cursor == 0 {
            N - 1
        } else {
            self.cursor - 1
        };
    }

    fn process(&mut self, input: f64, offset: f64) -> f64 {
        let first = (self.cursor + offset.floor() as usize) % N;
        let second = (first + 1) % N;
        let fraction = offset - offset.floor();
        self.push(input);
        self.samples[first] * (1.0 - fraction) + self.samples[second] * fraction
    }
}

/// Flutter and ToTape6 share a phase, a smoothed speed and the left seed.
/// Their sweep always restarts in the negative half of the sine wave.
#[derive(Debug)]
pub struct LinkedFlutter<const N: usize> {
    delay: [Delay<N>; 2],
    phase: f64,
    speed: f64,
    target: f64,
}

impl<const N: usize> Default for LinkedFlutter<N> {
    fn default() -> Self {
        Self {
            delay: Default::default(),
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
        let amount = f64::from(control).powf(2.0);
        Self {
            depth: amount * scale * 70.0,
            step: 0.0024 * amount / scale,
        }
    }
}

impl<const N: usize> LinkedFlutter<N> {
    pub fn reset(&mut self) {
        for line in &mut self.delay {
            line.reset();
        }
        self.phase = PI;
        self.speed = 0.5;
        self.target = 0.5;
    }

    pub fn process(&mut self, input: [f64; 2], seed: u32, settings: &LinkedSettings) -> [f64; 2] {
        let LinkedSettings { depth, step } = *settings;
        let offset = depth + depth * self.speed.powf(2.0) * self.phase.sin();
        self.speed = self.speed * (1.0 - step) + self.target * step;
        self.phase += self.speed * step;
        if self.phase >= TAU {
            self.phase -= PI;
            self.target = flutter_speed(seed);
        }
        std::array::from_fn(|i| self.delay[i].process(input[i], offset))
    }
}

/// Variable-delay read head. The mono processor uses just the current seed.
/// Stereo chooses between two speeds using the other channel's sweep.
#[derive(Debug)]
pub struct Transport {
    delay: Delay<1000>,
    phase: f64,
    speed: f64,
}

impl Default for Transport {
    fn default() -> Self {
        Self {
            delay: Delay::default(),
            phase: PI,
            speed: 0.5,
        }
    }
}

impl Transport {
    pub fn reset(&mut self) {
        self.delay.reset();
        self.phase = PI;
        self.speed = 0.5;
    }

    #[inline]
    fn read(&mut self, input: f64, flutter: &Flutter, next_speed: impl FnOnce() -> f64) -> f64 {
        let offset = flutter.depth + flutter.depth * self.phase.sin();
        self.phase += self.speed * flutter.frequency;
        if self.phase > TAU {
            self.phase -= TAU;
            self.speed = next_speed();
        }
        self.delay.process(input, offset)
    }

    fn stereo_speed(&self, seed: &mut u32) -> f64 {
        let a = flutter_speed(*seed);
        noise::xorshift(seed);
        let b = flutter_speed(*seed);
        let target = (self.phase + self.speed).sin();
        if (a - target).abs() < (b - target).abs() {
            a
        } else {
            b
        }
    }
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

    pub fn mono(&self, head: &mut Transport, input: f64, seed: u32) -> f64 {
        if self.depth == 0.0 {
            // Stop the modulation clock, but keep the tape moving.
            head.delay.push(input);
            return input;
        }
        head.read(input, self, || flutter_speed(seed))
    }

    pub fn stereo(
        &self,
        [left, right]: &mut [Transport; 2],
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
        let mut head = Transport::default();
        let storage = head.delay.samples.as_ptr();
        let flutter = Flutter {
            depth: 0.5,
            frequency: 0.0,
        };
        head.phase = 0.0;
        assert_eq!(flutter.mono(&mut head, 1.0, 0), 0.5);
        assert_eq!(flutter.mono(&mut head, 0.25, 0), 0.625);
        head.reset();
        assert_eq!(head.delay.samples.as_ptr(), storage);
        assert_eq!(head.delay.cursor, 0);
        assert!(head.delay.samples.iter().all(|&x| x == 0.0));
    }

    #[test]
    fn only_the_head_that_wraps_draws_an_extra_random_value() {
        let mut heads = [Transport::default(), Transport::default()];
        let mut noise = noise::Stereo::default();
        let mut next_left = noise.left;
        let right = noise.right;
        noise::xorshift(&mut next_left);
        heads[0].phase = TAU;
        Flutter::new(1.0, 1.0, 1.0).stereo(&mut heads, [0.0; 2], &mut noise);
        assert_eq!((noise.left, noise.right), (next_left, right));
    }

    #[test]
    fn zero_depth_records_without_advancing_the_tape_clock_or_noise() {
        let mut heads = [Transport::default(), Transport::default()];
        let mut noise = noise::Stereo::default();
        let seeds = (noise.left, noise.right);
        let bypass = Flutter::new(0.0, 1.0, 1.0);
        let one = Flutter {
            depth: 1.0,
            frequency: 0.0,
        };
        let stereo = [0.25, -0.5];
        for head in &mut heads {
            head.phase = TAU;
        }
        assert_eq!(bypass.stereo(&mut heads, stereo, &mut noise), stereo);
        assert_eq!(bypass.mono(&mut heads[0], 0.75, noise.left), 0.75);
        assert_eq!((noise.left, noise.right), seeds);
        for head in &mut heads {
            assert_eq!(head.phase, TAU);
            head.phase = 0.0;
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
            assert!(head.phase > PI);
            head.phase = 0.0;
        }
        assert_eq!(one.independent(&mut heads, [0.0; 2], &noise), input);
    }

    #[test]
    fn linked_transport_restarts_at_pi_and_clears_both_histories() {
        let mut heads = LinkedFlutter::<500>::default();
        let settings = LinkedSettings::new(1.0, 1.0);
        heads.phase = TAU;
        heads.process([1.0, -1.0], 1, &settings);
        assert!((PI..TAU).contains(&heads.phase));
        let storage = heads.delay.each_ref().map(|line| line.samples.as_ptr());
        heads.reset();
        assert_eq!(
            storage,
            heads.delay.each_ref().map(|line| line.samples.as_ptr())
        );
        assert_eq!((heads.phase, heads.target, heads.speed), (PI, 0.5, 0.5));
        assert!(
            heads
                .delay
                .iter()
                .all(|line| line.cursor == 0 && line.samples.iter().all(|&x| x == 0.0))
        );
    }
}
