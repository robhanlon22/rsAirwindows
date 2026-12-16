//! StarChild's moving delay taps. The original runs at host rate, while
//! StarChild2 interpolates the same reflections between lower-rate updates.

use crate::{Kernel, Precision, delay::History, noise, resample::Interpolator};

// At maximum spacing the 163rd active tap starts at 21,923 samples.
// Its upward sweep can add another 1,002 before the first tap turns.
const HISTORY: usize = 32_768;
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
    offsets: [usize; MAX_TAPS],
    tuning: Option<(usize, f32)>,
    next: usize,
    growing: bool,
    elapsed: u32,
}

impl Default for Sweep {
    fn default() -> Self {
        Self {
            offsets: [0; MAX_TAPS],
            next: 1,
            growing: true,
            tuning: None,
            elapsed: 1,
        }
    }
}

impl Sweep {
    fn configure(&mut self, grain: &Grain) {
        // A host block boundary or a change to the dry/wet mix must not
        // reset pitch motion. Keep the clock and direction on a retune.
        let tuning = (grain.count, grain.spacing);
        if self.tuning != Some(tuning) {
            self.tuning = Some(tuning);
            self.tune(grain);
        }
    }

    fn tune(&mut self, grain: &Grain) {
        for (offset, &prime) in self.offsets[..grain.count].iter_mut().zip(&PRIMES) {
            *offset = (f32::from(prime) * grain.spacing) as usize;
        }
    }

    fn advance(&mut self, grain: &Grain) {
        self.elapsed += 1;
        if self.elapsed as f32 <= grain.spacing {
            return;
        }
        self.elapsed = 1;
        // After reducing Grain the next tap may no longer be active.
        // Finish its turn without touching an old or uninitialized offset.
        if self.next < grain.count {
            let offset = &mut self.offsets[self.next];
            if self.growing {
                *offset += 1;
            } else {
                *offset -= 1;
            }
        }
        self.next += 1;
        if self.next < grain.count {
            return;
        }
        self.next = 0;
        let first = self.offsets[0] as f32;
        let origin = 11.0 * grain.spacing;
        if self.growing {
            if first > origin + 1000.0 {
                self.growing = false;
            }
        } else if first < origin {
            self.growing = true;
            self.tune(grain);
        }
    }
}

#[derive(Debug, Default)]
pub struct Reflections<const INTERPOLATE: bool> {
    noise: noise::Stereo,
    delay: History<f64, HISTORY>,
    sweep: Sweep,
    wear: [Wear; 2],
    interpolation: Interpolator,
}

impl<const INTERPOLATE: bool> Reflections<INTERPOLATE> {
    fn reflections(&mut self, input: [f64; 2], grain: &Grain) -> [f64; 2] {
        self.delay.push(input[0] + input[1]);
        self.sweep.advance(grain);

        // The original decrements the cursor before reading the taps.
        let mut sum = [0_i32; 2];
        for (&offset, gains) in self.sweep.offsets[..grain.count].iter().zip(&PAN).rev() {
            let sample = self.delay.at(offset - 1);
            for (lane, gain) in sum.iter_mut().zip(gains) {
                *lane = lane.wrapping_add((sample * gain) as i32);
            }
        }
        std::array::from_fn(|i| self.wear[i].apply(f64::from(sum[i]), &grain.weights) / grain.level)
    }
}

impl<const INTERPOLATE: bool> Kernel<3> for Reflections<INTERPOLATE> {
    fn reset(&mut self) {
        self.delay.reset();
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
        self.sweep.configure(&grain);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_covers_every_tap_at_maximum_spacing_and_pitch_excursion() {
        // Sustain can only shorten this spacing for a fixed count.
        for count in 7..=MAX_TAPS {
            let spacing = (3280.0 / count as f64 + 2.0) as f32;
            let longest = (spacing * f32::from(PRIMES[count - 1])) as usize;
            assert!(longest + 1002 <= HISTORY, "tap {count} starts at {longest}");
        }
    }

    #[test]
    fn the_pitch_sweep_can_turn_both_ways_across_short_blocks() {
        let grain = Grain::new(0., 0., false);
        let mut sweep = Sweep::default();
        sweep.configure(&grain);
        let first = sweep.offsets[0];
        let mut turned = false;
        for _ in 0..31000 {
            sweep.configure(&grain);
            sweep.advance(&grain);
            if !sweep.growing {
                turned = true;
            } else if turned {
                assert_eq!(sweep.offsets[0], first);
                return;
            }
        }
        panic!("pitch sweep never returned to its starting offset");
    }
}
