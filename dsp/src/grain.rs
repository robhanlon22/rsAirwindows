//! StarChild's moving taps. Clock the original motion in real time and
//! keep each edition's original rounding in the wear filter.

use crate::{Kernel, Precision, delay::History, noise, ramp, resample::WetClock};

// At maximum spacing the 163rd active tap starts at 21,923 samples.
// Its upward sweep can add another 1,002 before the first tap turns.
const HISTORY: usize = 32_768;
const MAX_TAPS: usize = 163;
const WEAR: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Grain {
    count: usize,
    spacing: f32,
    level: f64,
    weights: [f64; WEAR],
}

impl Grain {
    fn new(sustain: f32, grain: f32, second: bool) -> Self {
        let count = (f64::from(grain).powf(2.0) * 156.0 + 7.0) as usize;
        let spacing = (f64::from(sustain).powf(2.0) * (3280.0 / count as f64) + 2.0) as f32;
        let level = ((4 * count) as f64 * (count as f64).sqrt()) as f32;
        let width = (1.0 - f64::from(grain)) * 9.0 + 1.0;
        let mut remaining = width as f32;
        // Only the original rounds the normalizer to float.
        let normalizer = if second { width } else { f64::from(remaining) };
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

#[derive(Debug, Default, Clone)]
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

#[derive(Debug, Clone)]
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

#[derive(Debug, Default, Clone)]
struct Voice {
    sweep: Sweep,
    wear: [Wear; 2],
}

impl Voice {
    fn read(&mut self, delay: &History<f64, HISTORY>, grain: &Grain, ahead: usize) -> [f64; 2] {
        self.sweep.configure(grain);
        self.sweep.advance(grain);

        // The original decrements the cursor before reading the taps.
        let mut sum = [0_i32; 2];
        for (&offset, gains) in self.sweep.offsets[..grain.count].iter().zip(&PAN).rev() {
            let sample = delay.at(offset - 1 - ahead);
            for (lane, gain) in sum.iter_mut().zip(gains) {
                *lane = lane.wrapping_add((sample * gain) as i32);
            }
        }
        std::array::from_fn(|i| self.wear[i].apply(f64::from(sum[i]), &grain.weights) / grain.level)
    }
}

#[derive(Debug, Default)]
pub struct Reflections<const SECOND: bool> {
    noise: noise::Stereo,
    delay: History<f64, HISTORY>,
    clock: WetClock,
    voices: [Voice; 2],
    fade: ramp::Crossfade<Grain>,
    mix: ramp::Control,
}

impl<const SECOND: bool> Kernel<3> for Reflections<SECOND> {
    fn reset(&mut self) {
        self.delay.reset();
        self.voices = Default::default();
        self.noise = noise::Stereo::default();
        self.clock = WetClock::default();
        self.fade = ramp::Crossfade::default();
        self.mix = ramp::Control::default();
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
        let grain = Grain::new(sustain, grain, SECOND);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            if let Some([left, right]) = self.clock.input(dry, rate) {
                self.delay.push(left + right);
                let ahead = self.clock.lookahead();
                // Retuning changes the prime spacings, pitch sweep and
                // wear history together. Share only the source recording.
                let echo =
                    self.fade
                        .render_with(grain, WetClock::BASE, &mut self.voices, |g, voice| {
                            voice.read(&self.delay, &g, ahead)
                        });
                self.clock.push(echo);
            }
            let wet = self.clock.aligned();
            let gain = self.mix.at_rate(f64::from(mix), rate);
            let dry_gain = f64::from((1.0 - gain) as f32);
            let frame = std::array::from_fn(|i| wet[i] * gain + dry[i] * dry_gain);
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

const PRIMES: [u16; MAX_TAPS] = crate::taps::Positions::OddPrimes.starting_at(11);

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
