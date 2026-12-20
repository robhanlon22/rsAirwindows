//! ToTape5 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, bass::Subsonic, clip, noise, ramp::Crossfade, tape::tone};

type Clocked = airwindows_dsp::resample::Return<State, 6, 5>;
airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<Clocked,6>, metadata::METADATA);

const HEAD_GAIN: f64 = 0.6180339887498949;

#[derive(Debug, Default)]
struct State {
    flutter: Flutter,
    channels: [Channel; 2],
    bank: usize,
    length: Crossfade<usize>,
    noise: noise::Stereo,
}

#[derive(Debug)]
struct Flutter {
    // The design clock limits the oldest tap to age two plus two interpolation samples.
    history: [[f64; 2]; 5],
    write: usize,
    speed: f64,
    target: f64,
    sweep: f64,
}

impl Default for Flutter {
    fn default() -> Self {
        Self {
            history: [[0.0; 2]; 5],
            write: 0,
            speed: 0.5,
            target: 0.5,
            sweep: 0.0,
        }
    }
}

struct Motion {
    depth: f64,
    acceleration: f64,
}

impl Flutter {
    fn process(&mut self, frame: [f64; 2], random: f64, motion: &Motion) -> [f64; 2] {
        let write = self.write;
        self.history[write] = frame;
        self.write = (write + 1) % self.history.len();
        // The oscillator keeps running at zero, just as at an arbitrarily
        // small depth. Only the interpolation is bypassed.
        let phase = self.sweep;
        self.speed = self.target * 0.005 + self.speed * 0.995;
        self.sweep += self.speed * 0.005;
        self.sweep += self.sweep * motion.acceleration;
        if self.sweep >= std::f64::consts::TAU {
            self.sweep = 0.0;
            self.target = 0.02 + random * 0.98;
        }
        if motion.depth == 0. {
            return frame;
        }
        let offset = (1.0 + phase.sin()) * motion.depth;
        let tap =
            |age: usize| self.history[(write + self.history.len() - age) % self.history.len()];
        let age = offset.floor() as usize;
        let fraction = offset - offset.floor();
        let [a, b, c] = [tap(age), tap(age + 1), tap(age + 2)];
        std::array::from_fn(|i| {
            a[i] * (1.0 - fraction) + b[i] * fraction
                - c[i] * (2. * fraction * (1. - fraction)) * 0.2113248654051871
        })
    }
}

// At 44.1 kHz the three lengths require only two recurrences.
// Zero and one share a feedback sample. At zero, the second
// read is the sample just written. Keep both histories live.
#[derive(Debug, Default)]
struct HeadDelay {
    one: f64,
    two: [f64; 2],
}

impl HeadDelay {
    fn process(&mut self, head: f64, (a, b, mix): (usize, usize, f64)) -> f64 {
        let last = self.one;
        self.one = noise::flush_tiny(head - last * HEAD_GAIN);
        let old = self.two[1];
        let next = noise::flush_tiny(head - old * HEAD_GAIN);
        self.two = [next, self.two[0]];
        let responses = [2. * self.one, self.one + last, next + old];
        responses[a] * (1. - mix) + responses[b] * mix
    }
}

#[derive(Debug, Default)]
struct Channel {
    mid: [f64; 3],
    head: [f64; 3],
    delay: HeadDelay,
    boost: f64,
    low: Subsonic,
}

struct Tone {
    gain: f64,
    head_gain: f64,
}

impl Channel {
    fn process(
        &mut self,
        input: f64,
        roll: &tone::Roll,
        tone: &Tone,
        delay: (usize, usize, f64),
    ) -> f64 {
        self.low.release(input, 1., [&mut self.head, &mut self.mid]);
        let input = input * tone.gain;
        let loss = roll.highs(input, &mut self.mid);
        let saturated = clip::sine(input - loss) * HEAD_GAIN;
        let resonance = roll.resonance(input, &mut self.head, 0.044);
        let head = self.delay.process(resonance, delay);
        let correction = loss - head * (tone.head_gain + self.boost);
        self.boost = (self.boost * (1.0 - 1e-6) + saturated.abs() * 0.0001).min(0.01);
        self.low.remove(saturated, 1e-6, correction)
    }
}

impl Kernel<6> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [louder, softer, fatter, flutter, output, _] = params.map(f64::from);
        debug_assert_eq!(sample_rate, 44_100.);
        let soften = softer.powf(2.0);
        let spread = 0.06 + soften / 10.0;
        let roll_amount = 1.0 - soften * 0.45;
        let head = fatter.powf(2.0);
        let tone = Tone {
            gain: (louder + 1.0).powf(3.0),
            head_gain: head * head.abs(),
        };
        let length = ((head + 0.3) * 2.2) as usize;
        let depth = flutter.powf(2.0);
        let motion = Motion {
            depth,
            acceleration: 0.0006 * depth,
        };
        for (l, r) in left.iter_mut().zip(right) {
            let dry = [*l, *r].map(noise::flush_tiny);
            let random = f64::from(self.noise.left) / noise::UINT_MAX;
            let input = self.flutter.process(dry, random, &motion);
            let roll = tone::Roll::new(self.bank, random * spread, roll_amount);
            let delay = self.length.advance(length, sample_rate);
            let frame = std::array::from_fn(|i| {
                self.channels[i].process(input[i], &roll, &tone, delay) * output
            });
            self.bank = (self.bank + 1) % 3;
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_reads_the_new_sample_and_both_delays_keep_their_own_feedback() {
        for n in 0..=2 {
            let mut delay = HeadDelay::default();
            let mut reference = [0.; 3];
            let mut cursor = 0;
            for i in 0..8192 {
                let x = if i < 4096 {
                    (f64::from(i) * 0.23).sin()
                } else {
                    0.
                };
                let read = if cursor == 0 { n } else { cursor - 1 };
                reference[cursor] = noise::flush_tiny(x - reference[read] * HEAD_GAIN);
                let expected = reference[cursor] + reference[read];
                assert_eq!(delay.process(x, (n, n, 0.)), expected);
                cursor = read;
            }
        }
    }

    #[test]
    fn inactive_lengths_cannot_replay_a_frozen_head() {
        let mut delay = HeadDelay::default();
        delay.process(1., (2, 2, 0.));
        for _ in 0..4096 {
            delay.process(0., (0, 0, 0.));
        }
        assert_eq!(delay.process(0., (2, 2, 0.)), 0.);
    }

    #[test]
    fn flutter_has_no_jump_at_a_whole_sample() {
        for depth in [0.5, 1.] {
            let read = |d| {
                let mut delay = Flutter {
                    sweep: std::f64::consts::FRAC_PI_2,
                    ..Default::default()
                };
                delay.history = [[0.125, -0.125]; 5];
                delay.process(
                    [1., -1.],
                    0.,
                    &Motion {
                        depth: d,
                        acceleration: 0.,
                    },
                )
            };
            let before = read(depth - 1e-10);
            let at = read(depth);
            assert!((before[0] - at[0]).abs() < 1e-9);
            assert!((before[1] - at[1]).abs() < 1e-9);
        }
    }

    #[test]
    fn bypass_keeps_writing_and_the_oldest_flutter_tap_survives_wrap() {
        let mut delay = Flutter::default();
        let mut motion = Motion {
            depth: 0.0,
            acceleration: 0.0,
        };
        let impulse = [1.0, -1.0];
        for _ in 0..4 {
            delay.process([0.0; 2], 0.0, &motion);
        }
        assert_eq!(delay.process(impulse, 0.0, &motion), impulse);
        for _ in 0..2 {
            delay.process([0.0; 2], 0.0, &motion);
        }
        delay.sweep = std::f64::consts::FRAC_PI_2;
        motion.depth = 0.75;
        let tap = 0.5 * 0.2113248654051871;
        assert_eq!(delay.process([0.0; 2], 0.0, &motion), [-tap, tap]);
    }
}
