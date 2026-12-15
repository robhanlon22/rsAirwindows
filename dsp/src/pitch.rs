//! Moving pitch taps and zero-crossing splice engines.

pub mod detune;

// GlitchShifter and TripleSpread use zero crossings to choose a splice.
use crate::{Precision, noise, propagation::Air};

const SCALE: f64 = 8388352.0;
const CROSSINGS: usize = 256;

#[derive(Debug, Default, Clone, Copy)]
struct Crossing {
    position: i32,
    samples: [i32; 3],
}

fn crossed(a: i32, b: i32) -> bool {
    a > 0 && b < 0 || a < 0 && b > 0
}

#[derive(Debug)]
struct Channel {
    air: Air,
    line: Box<[i32]>,
    crossings: Box<[Crossing]>,
    next: usize,
    count: usize,
    position: f64,
    history: [i32; 3],
    since_crossing: i32,
}

impl Default for Channel {
    fn default() -> Self {
        Self {
            air: Default::default(),
            line: vec![0; 131076].into_boxed_slice(),
            crossings: vec![Crossing::default(); CROSSINGS + 1].into_boxed_slice(),
            next: 0,
            count: 0,
            position: 0.0,
            history: [0; 3],
            since_crossing: 0,
        }
    }
}

impl Channel {
    fn reset(&mut self) {
        self.air = Default::default();
        self.line.fill(0);
        self.crossings.fill(Crossing::default());
        self.clear_crossings();
        self.position = 0.0;
        self.history = [0; 3];
        self.since_crossing = 0;
    }

    fn clear_crossings(&mut self) {
        self.next = 0;
        self.count = 0;
    }

    fn record(&mut self, input: f64, write: i32, width: i32, feedback: f64) {
        let sample = (input * SCALE + f64::from(self.history[0]) * feedback) as i32;
        self.line[write as usize] = sample;
        self.line[(write + width) as usize] = sample;
        let previous = |offset: i32| {
            let index = write - offset;
            self.line[if index < 0 { index + width } else { index } as usize]
        };
        if crossed(previous(1), sample) {
            self.next = (self.next + 1) % (CROSSINGS + 1);
            self.count = (self.count + 1).min(CROSSINGS);
            self.crossings[self.next] = Crossing {
                position: write,
                samples: [sample, previous(1), previous(2)],
            };
        }
    }

    fn splice(&mut self, wrapped: f64, bias: f64) {
        self.position = if self.count == 0 {
            wrapped
        } else {
            let [last, third, fourth] = self.history;
            let mut lowest = 99999999.0;
            let mut best = 0;
            // Upstream compares the latest output twice and the fourth
            // against silence. Preserve its signed score and tie order.
            for scan in (0..self.count).rev() {
                let mut i = scan + self.next;
                if i > CROSSINGS {
                    i -= CROSSINGS;
                }
                let [a, b, c] = self.crossings[i].samples;
                let difference = last
                    .wrapping_sub(a)
                    .wrapping_add(last.wrapping_sub(b))
                    .wrapping_add(third.wrapping_sub(c))
                    .wrapping_add(fourth);
                let score = f64::from(difference) - scan as f64 * bias;
                if score < lowest {
                    lowest = score;
                    best = i;
                }
            }
            f64::from(self.crossings[best].position - self.since_crossing)
        };
        self.clear_crossings();
    }

    fn read(&self, write: i32, width: i32) -> i32 {
        let raw = write - self.position.floor() as i32;
        // Zero and width are distinct legal endpoints of the mirrored buffer.
        let index = if raw > width {
            1 + (raw - 1) % width
        } else if raw < 0 {
            raw.rem_euclid(width)
        } else {
            raw
        } as usize;
        let fraction = self.position - self.position.floor();
        let a = self.line[index];
        let b = self.line[index + 1];
        let c = self.line[index + 2];
        let correction = a.wrapping_sub(b).wrapping_sub(b.wrapping_sub(c)) / 50;
        let first = (f64::from(a) * (1.0 - fraction)) as i32;
        let last = (f64::from(c) * fraction) as i32;
        first
            .wrapping_add(b)
            .wrapping_add(last)
            .wrapping_sub(correction)
            / 2
    }

    fn shift(&mut self, write: i32, width: i32, speed: f64, bias: f64) -> f64 {
        self.position -= speed;
        let limit = f64::from(width);
        let mut splicing = false;
        if self.position > limit {
            self.splice(self.position - limit, bias);
            splicing = true;
        }
        if self.position < 0.0 {
            self.splice(self.position + limit, bias);
            splicing = true;
        }
        let mut sample = self.read(write, width);
        let [last, third, _] = self.history;
        let predicted = last.wrapping_add(last.wrapping_sub(third));
        if f64::from(sample.wrapping_abs()) > SCALE {
            sample = predicted;
        }
        self.since_crossing += 1;
        if splicing {
            sample = sample.wrapping_add(predicted) / 2;
        }
        if self.since_crossing > width || crossed(last, sample) {
            self.since_crossing = 0;
        }
        self.history = [sample, last, third];
        f64::from(sample) / SCALE
    }
}

#[derive(Debug, Default)]
pub struct Shifter {
    channels: [Channel; 2],
    noise: noise::Stereo,
    width: i32,
    write: i32,
    flip: bool,
}

#[derive(Debug)]
pub struct Tuning {
    pub speeds: [f64; 2],
    pub tightness: f32,
    pub feedback: f64,
    pub wet: f64,
}

impl Shifter {
    pub fn reset(&mut self) {
        self.channels.iter_mut().for_each(Channel::reset);
        self.noise = Default::default();
        self.width = 0;
        self.write = 0;
        self.flip = false;
    }

    pub fn render(
        &mut self,
        precision: Precision,
        tuning: Tuning,
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let width =
            (65536.0 - (1.0 - f64::from(1.0 - tuning.tightness).powf(2.0)) * 65530.0) as i32;
        let bias = f64::from(tuning.tightness).powf(3.0);
        let wet = tuning.wet;
        for (l, r) in left.iter_mut().zip(right) {
            if self.width != width {
                self.channels.iter_mut().for_each(Channel::clear_crossings);
                self.width = width;
            }
            self.write += 1;
            if self.write > width {
                self.write = 0;
            }
            let dry = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|ch| {
                let channel = &mut self.channels[ch];
                let input = channel.air.process(dry[ch], self.flip);
                channel.record(input, self.write, width, tuning.feedback);
                let shifted = channel.shift(self.write, width, tuning.speeds[ch], bias);
                (dry[ch] * (1.0 - wet) + shifted * wet).clamp(-4.0, 4.0)
            });
            self.flip = !self.flip;
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extreme_samples_use_fixed_width_arithmetic() {
        let mut channel = Channel::default();
        channel.line[..3].copy_from_slice(&[i32::MAX, i32::MIN, i32::MAX]);
        assert_eq!(channel.read(0, 6), 0);
    }
}
