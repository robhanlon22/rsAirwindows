//! ToTape5 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision, bass::Subsonic, clip, math, noise, stages, tape::tone,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ToTape5",
    "rstott",
    &[
        Parameter::new("Louder", 0.25),
        Parameter::new("Softer", 0.0),
        Parameter::new("Fatter", 0.0),
        Parameter::new("Flutter", 0.0),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

const HEAD_GAIN: f64 = 0.6180339887498949;

#[derive(Debug, Default)]
struct State {
    flutter: Flutter,
    channels: [Channel; 2],
    bank: usize,
    noise: noise::Stereo,
}

#[derive(Debug)]
struct Flutter {
    // At 192 kHz the maximum offset is 8.71 samples, plus two interpolation taps.
    history: [[f64; 2]; 11],
    write: usize,
    speed: f64,
    target: f64,
    sweep: f64,
}

impl Default for Flutter {
    fn default() -> Self {
        Self {
            history: [[0.0; 2]; 11],
            write: 0,
            speed: 0.5,
            target: 0.5,
            sweep: 0.0,
        }
    }
}

struct Motion {
    depth: f64,
    step: f64,
    acceleration: f64,
}

impl Flutter {
    fn process(&mut self, frame: [f64; 2], random: f64, motion: &Motion) -> [f64; 2] {
        let write = self.write;
        self.history[write] = frame;
        self.write = (write + 1) % self.history.len();
        if motion.depth == 0.0 {
            return frame;
        }
        let offset = (1.0 + self.sweep.sin()) * motion.depth;
        self.speed = self.target * motion.step + self.speed * (1.0 - motion.step);
        self.sweep += self.speed * motion.step;
        self.sweep += self.sweep * motion.acceleration;
        if self.sweep >= std::f64::consts::TAU {
            self.sweep = 0.0;
            self.target = 0.02 + random * 0.98;
        }
        let tap =
            |age: usize| self.history[(write + self.history.len() - age) % self.history.len()];
        let age = offset.floor() as usize;
        let fraction = offset - offset.floor();
        let [a, b, c] = [tap(age), tap(age + 1), tap(age + 2)];
        std::array::from_fn(|i| {
            a[i] * (1.0 - fraction) + b[i] * fraction - c[i] * fraction * 0.2113248654051871
        })
    }
}

#[derive(Debug, Default)]
struct HeadDelay {
    // floor(1.3 * 2.2 * 192000 / 44100) = 12, inclusive.
    history: [f64; 13],
    depth: stages::Depth<13>,
    cursor: usize,
}

impl HeadDelay {
    fn retune(&mut self, last: usize, frames: usize) {
        // Preserve quick changes in Fatter while retiring slots that have
        // stayed outside the delay long enough to hold a previous note.
        self.depth.active(&mut self.history, last + 1, frames);
    }

    fn process(&mut self, head: f64, last: usize) -> f64 {
        // Retuning can leave the old write slot beyond the new end. Wrap just
        // the read head, retaining the write for when the delay grows again.
        let next = self.cursor.checked_sub(1).unwrap_or(last).min(last);
        let stored = noise::flush_tiny(head - self.history[next] * HEAD_GAIN);
        self.history[self.cursor] = stored;
        self.cursor = next;
        // At length zero the return is the sample we just wrote.
        stored + self.history[next]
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
    scale: f64,
    gain: f64,
    head_gain: f64,
    head_frequency: f64,
    delay: usize,
    cutoff: f64,
    boost: f64,
}

impl Channel {
    fn process(&mut self, input: f64, roll: &tone::Roll, tone: &Tone) -> f64 {
        self.low
            .release(input, tone.scale, [&mut self.head, &mut self.mid]);
        let input = input * tone.gain;
        let loss = roll.highs(input, &mut self.mid);
        let saturated = clip::sine(input - loss) * HEAD_GAIN;
        let resonance = roll.resonance(input, &mut self.head, tone.head_frequency);
        let head = self.delay.process(resonance, tone.delay);
        let correction = loss - head * (tone.head_gain + self.boost);
        self.boost = (self.boost * (1.0 - tone.cutoff) + saturated.abs() * tone.boost).min(0.01);
        self.low.remove(saturated, tone.cutoff, correction)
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
        let [louder, softer, fatter, flutter, output, wet] = params.map(f64::from);
        let scale = math::scale(sample_rate);
        let soften = softer.powf(2.0);
        let spread = 0.06 + soften / 10.0;
        let roll_amount = (1.0 - soften * 0.45) / scale;
        let head = fatter.powf(2.0);
        let tone = Tone {
            scale,
            gain: (louder + 1.0).powf(3.0),
            head_gain: head * head.abs(),
            head_frequency: 0.044 / scale,
            delay: ((head + 0.3) * 2.2 * scale).floor() as usize,
            cutoff: 1e-6 / scale,
            boost: 0.0001 / scale,
        };
        let depth = flutter.powf(2.0) * scale;
        let motion = Motion {
            depth,
            step: 0.005 / scale,
            acceleration: 0.0006 * depth / scale,
        };
        for channel in &mut self.channels {
            channel.delay.retune(tone.delay, left.len());
        }
        for (l, r) in left.iter_mut().zip(right) {
            let dry = [*l, *r].map(noise::flush_tiny);
            let random = f64::from(self.noise.left) / noise::UINT_MAX;
            let input = self.flutter.process(dry, random, &motion);
            let roll = tone::Roll::new(self.bank, random * spread, roll_amount);
            let frame =
                std::array::from_fn(|i| self.channels[i].process(input[i], &roll, &tone) * output);
            self.bank = (self.bank + 1) % 3;
            [*l, *r] = self.noise.output(math::mix(dry, frame, wet), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn head_delay_writes_before_wrap_and_reads_again_at_zero_length() {
        let mut delay = HeadDelay::default();
        assert_eq!(delay.process(1.0, 12), 1.0);
        assert_eq!(delay.process(0.25, 0), 0.25 - HEAD_GAIN + 1.0);
        assert_eq!(
            delay.process(0.0, 12),
            (0.25 - HEAD_GAIN) * (1.0 - HEAD_GAIN)
        );
        let mut zero = HeadDelay::default();
        assert_eq!(zero.process(1.0, 0), 2.0);
        assert_eq!(zero.process(0.0, 0), -2.0 * HEAD_GAIN);
    }

    #[test]
    fn a_shorter_head_delay_retires_only_inactive_slots() {
        let mut delay = HeadDelay::default();
        delay.retune(12, 1);
        delay.history.fill(0.25);
        delay.retune(2, 1024);
        delay.retune(5, 1024);
        delay.retune(12, 1);
        assert_eq!(delay.history[..6], [0.25; 6]);
        assert_eq!(delay.history[6..], [0.; 7]);
    }

    #[test]
    fn bypass_keeps_writing_and_the_oldest_flutter_tap_survives_wrap() {
        let mut delay = Flutter::default();
        let mut motion = Motion {
            depth: 0.0,
            step: 0.0,
            acceleration: 0.0,
        };
        let impulse = [1.0, -1.0];
        for _ in 0..10 {
            delay.process([0.0; 2], 0.0, &motion);
        }
        assert_eq!(delay.process(impulse, 0.0, &motion), impulse);
        for _ in 0..9 {
            delay.process([0.0; 2], 0.0, &motion);
        }
        delay.sweep = std::f64::consts::FRAC_PI_2;
        motion.depth = 4.25;
        let tap = 0.5 * 0.2113248654051871;
        assert_eq!(delay.process([0.0; 2], 0.0, &motion), [-tap, tap]);
    }
}
