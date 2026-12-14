//! StarChild's moving delay taps. The original runs at host rate, while
//! StarChild2 interpolates the same reflections between lower-rate updates.

use crate::{noise, resample::Interpolator, Kernel, Precision};

const MIRROR: usize = 22050;
const MAX_TAPS: usize = 163;
const WEAR: usize = 10;

#[derive(Debug)]
struct Grain {
    count: usize,
    spacing: f32,
    level: f64,
    weights: [f64; WEAR],
}

impl Grain {
    fn new(sustain: f32, grain: f32, interpolate: bool) -> Self {
        let count = (f64::from(grain).powf(2.0) * 156.0 + 7.0) as usize;
        let spacing = (f64::from(sustain).powf(2.0) * (3280.0 / count as f64) + 2.0) as f32;
        let level = ((4 * count) as f64 * (count as f64).sqrt()) as f32;
        let width = (1.0 - f64::from(grain)) * 9.0 + 1.0;
        let mut remaining = width as f32;
        // Only the original rounds the normalizer to float.
        let normalizer = if interpolate {
            width
        } else {
            f64::from(remaining)
        };
        let weights = std::array::from_fn(|_| {
            let amount = remaining.min(1.0);
            remaining -= amount;
            f64::from(amount) / normalizer
        });
        Self {
            count,
            spacing,
            level: f64::from(level),
            weights,
        }
    }
}

#[derive(Debug, Default)]
struct Wear {
    differences: [f64; WEAR],
    previous: f64,
}

impl Wear {
    fn apply(&mut self, input: f64, weights: &[f64; WEAR]) -> f64 {
        self.differences.copy_within(..WEAR - 1, 1);
        let difference = input - self.previous;
        self.previous = input;
        self.differences[0] = f64::from(difference as f32);
        // The accumulator rounds after each multiply-add in both precisions.
        let mut sum = (self.differences[0] * weights[0]) as f32;
        for (&sample, &weight) in self.differences[1..].iter().zip(&weights[1..]) {
            sum = (f64::from(sum) + sample * weight) as f32;
        }
        input + f64::from((difference + f64::from(sum)) as f32)
    }
}

#[derive(Debug)]
struct Sweep {
    offsets: [i32; MAX_TAPS],
    next: usize,
    direction: i32,
    elapsed: u32,
}

impl Default for Sweep {
    fn default() -> Self {
        Self {
            offsets: [0; MAX_TAPS],
            next: 1,
            direction: 1,
            elapsed: 1,
        }
    }
}

impl Sweep {
    fn tune(&mut self, spacing: f32) {
        for (offset, prime) in self.offsets.iter_mut().zip(PRIMES) {
            *offset = (f32::from(prime) * spacing) as i32;
        }
    }

    fn advance(&mut self, grain: &Grain) {
        self.elapsed += 1;
        if self.elapsed as f32 <= grain.spacing {
            return;
        }
        self.elapsed = 1;
        self.offsets[self.next] += self.direction;
        self.next += 1;
        if self.next < grain.count {
            return;
        }
        self.next = 0;
        let first = self.offsets[0] as f32;
        let origin = 11.0 * grain.spacing;
        if self.direction > 0 {
            if first > origin + 1000.0 {
                self.direction = -1;
            }
        } else if first < origin {
            self.direction = 1;
            self.tune(grain.spacing);
        }
    }
}

#[derive(Debug)]
pub(crate) struct Reflections<const INTERPOLATE: bool> {
    noise: noise::Stereo,
    delay: Box<[f64]>,
    cursor: usize,
    sweep: Sweep,
    wear: [Wear; 2],
    interpolation: Interpolator,
}

impl<const INTERPOLATE: bool> Default for Reflections<INTERPOLATE> {
    fn default() -> Self {
        Self {
            noise: noise::Stereo::default(),
            delay: vec![0.0; 45102].into_boxed_slice(),
            cursor: 0,
            sweep: Sweep::default(),
            wear: Default::default(),
            interpolation: Interpolator::default(),
        }
    }
}

impl<const INTERPOLATE: bool> Reflections<INTERPOLATE> {
    fn reflections(&mut self, input: [f64; 2], grain: &Grain) -> [f64; 2] {
        let mono = input[0] + input[1];
        self.delay[self.cursor] = mono;
        self.delay[self.cursor + MIRROR] = mono;
        self.sweep.advance(grain);

        // The original decrements the cursor before reading the taps.
        let mut sum = [0_i32; 2];
        for (&offset, gains) in self.sweep.offsets[..grain.count].iter().zip(&PAN).rev() {
            let sample = self.delay[self.cursor + offset as usize - 1];
            for (lane, gain) in sum.iter_mut().zip(gains) {
                *lane = lane.wrapping_add((sample * gain) as i32);
            }
        }
        self.cursor = self.cursor.checked_sub(1).unwrap_or(MIRROR);
        std::array::from_fn(|i| self.wear[i].apply(f64::from(sum[i]), &grain.weights) / grain.level)
    }
}

impl<const INTERPOLATE: bool> Kernel<3> for Reflections<INTERPOLATE> {
    fn reset(&mut self) {
        self.delay.fill(0.0);
        self.cursor = 0;
        self.sweep = Sweep::default();
        self.wear = Default::default();
        self.noise = noise::Stereo::default();
        self.interpolation = Interpolator::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[sustain, grain, mix] = params;
        let grain = Grain::new(sustain, grain, INTERPOLATE);
        // Retune at each host block while preserving the direction and tap cursor.
        self.sweep.tune(grain.spacing);
        if INTERPOLATE {
            self.interpolation.configure(crate::math::scale(rate));
        }
        let dry_gain = f64::from((1.0 - f64::from(mix)) as f32);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let wet = if INTERPOLATE {
                if self.interpolation.advance() {
                    let echoes = self.reflections(dry, &grain);
                    self.interpolation.push(echoes);
                }
                self.interpolation.frame()
            } else {
                self.reflections(dry, &grain)
            };
            let frame = std::array::from_fn(|i| wet[i] * f64::from(mix) + dry[i] * dry_gain);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

// The final digit of the delay prime sets its position in the stereo image.
const PAN: [[f64; 2]; MAX_TAPS] = {
    let mut gains = [[0.0; 2]; MAX_TAPS];
    let mut i = 0;
    while i < MAX_TAPS {
        let weight = PRIMES[i] as f64;
        gains[i] = match PRIMES[i] % 10 {
            1 => [0.0, weight],
            3 => [weight * 0.25, weight * 0.75],
            7 => [weight * 0.75, weight * 0.25],
            9 => [weight, 0.0],
            _ => unreachable!(),
        };
        i += 1;
    }
    gains
};

const PRIMES: [u16; MAX_TAPS] = [
    11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83, 89, 97, 101, 103,
    107, 109, 113, 127, 131, 137, 139, 149, 151, 157, 163, 167, 173, 179, 181, 191, 193, 197, 199,
    211, 223, 227, 229, 233, 239, 241, 251, 257, 263, 269, 271, 277, 281, 283, 293, 307, 311, 313,
    317, 331, 337, 347, 349, 353, 359, 367, 373, 379, 383, 389, 397, 401, 409, 419, 421, 431, 433,
    439, 443, 449, 457, 461, 463, 467, 479, 487, 491, 499, 503, 509, 521, 523, 541, 547, 557, 563,
    569, 571, 577, 587, 593, 599, 601, 607, 613, 617, 619, 631, 641, 643, 647, 653, 659, 661, 673,
    677, 683, 691, 701, 709, 719, 727, 733, 739, 743, 751, 757, 761, 769, 773, 787, 797, 809, 811,
    821, 823, 827, 829, 839, 853, 857, 859, 863, 877, 881, 883, 887, 907, 911, 919, 929, 937, 941,
    947, 953, 967, 971, 977, 983, 991,
];
