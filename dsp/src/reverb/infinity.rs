//! Infinity's four parallel allpasses feed two independent four-line
//! feedback networks. Both generations use the same tap order within a
//! group and the same three low-pass filters around the delay network.

use super::{StereoDelay, four};
use crate::{
    biquad::TransposedState,
    filters::{Coefficients, Lowpass},
    math::infinity_feedback_gain,
};
use std::array;

type Frame = [f64; 2];
const ALLPASS: [usize; 4] = [43, 41, 37, 31];
const TAIL: [usize; 8] = [79, 73, 71, 67, 61, 59, 53, 47];

#[derive(Debug, Default)]
struct Filter {
    coefficients: Coefficients,
    channels: [TransposedState; 2],
}

impl Filter {
    fn process(&mut self, frame: Frame) -> Frame {
        array::from_fn(|i| self.channels[i].filter(frame[i], self.coefficients))
    }
}

#[derive(Debug)]
struct Allpasses {
    delays: [StereoDelay; 4],
    lengths: [usize; 4],
}

impl Default for Allpasses {
    fn default() -> Self {
        Self {
            delays: ALLPASS.map(|length| StereoDelay::new(length * 100)),
            lengths: ALLPASS,
        }
    }
}

impl Allpasses {
    fn process(&mut self, input: Frame) -> [Frame; 4] {
        array::from_fn(|i| self.delays[i].allpass(input, self.lengths[i], 0.5))
    }
}

#[derive(Debug)]
struct Tail {
    delays: [StereoDelay; 8],
    lengths: [usize; 8],
    feedback: [Frame; 8],
}

impl Default for Tail {
    fn default() -> Self {
        Self {
            delays: TAIL.map(|length| StereoDelay::new(length * 100)),
            lengths: TAIL,
            feedback: [[0.0; 2]; 8],
        }
    }
}

impl Tail {
    fn process(
        &mut self,
        sends: [Frame; 8],
        dry: Frame,
        feedback: f64,
        damping: [f64; 8],
    ) -> Frame {
        let taps: [Frame; 8] = array::from_fn(|i| {
            let write = array::from_fn(|ch| sends[i][ch] + self.feedback[i][ch] * feedback);
            let line = &mut self.delays[i];
            let tap = line.push(write, self.lengths[i]);
            // Damping interpolates between the new cursor and its successor.
            // The second read must leave the write cursor where push put it.
            if damping[i] == 0.0 {
                return tap;
            }
            let ahead = line.read_ahead(self.lengths[i]);
            array::from_fn(|ch| tap[ch] * (1.0 - damping[i]) + ahead[ch] * damping[i])
        });
        array::from_fn(|ch| {
            let dry_gain = infinity_feedback_gain(dry[ch]);
            for start in [0, 4] {
                let group = array::from_fn(|i| taps[start + i][ch]);
                let reflected = four::diffuse(group);
                // Each group's first line limits its own return. The other
                // three follow the dry input on the corresponding channel.
                self.feedback[start][ch] = reflected[0] * infinity_feedback_gain(group[0]);
                for (i, sample) in reflected.iter().enumerate().skip(1) {
                    self.feedback[start + i][ch] = sample * dry_gain;
                }
            }
            let [a, b, c, d, e, f, g, h] = taps.map(|tap| tap[ch]);
            (a + b + c + d + e + f + g + h) / 8.0
        })
    }
}

#[derive(Debug, Default)]
pub struct Network {
    input: Filter,
    allpasses: Allpasses,
    tail: Tail,
    before_decode: Filter,
    after_decode: Filter,
}

impl Network {
    pub fn reset(&mut self) {
        for line in self
            .allpasses
            .delays
            .iter_mut()
            .chain(&mut self.tail.delays)
        {
            line.reset();
        }
        self.tail.feedback = [[0.0; 2]; 8];
        self.input = Filter::default();
        self.before_decode = Filter::default();
        self.after_decode = Filter::default();
    }

    pub fn tune(&mut self, rate: f64, filter: f64, size: f64) {
        let cutoff = (filter.powf(2.0) * 9900.0 + 100.0) / rate;
        self.input.coefficients = Coefficients::tune::<Lowpass>(cutoff, 0.6180339887498949);
        self.before_decode.coefficients =
            Coefficients::tune::<Lowpass>(cutoff, filter * 0.5 + 0.11803398874989485);
        self.after_decode.coefficients = Coefficients::tune::<Lowpass>(cutoff, 0.5);
        // Size automation changes the active lengths without clearing a
        // tail or rewinding a cursor that now lies past its shorter ring.
        self.allpasses.lengths = ALLPASS.map(|x| (x as f64 * size) as usize);
        self.tail.lengths = TAIL.map(|x| (x as f64 * size) as usize);
    }

    pub fn filter(&mut self, dry: Frame) -> Frame {
        self.input.process(dry)
    }

    pub fn diffuse(&mut self, input: Frame) -> [Frame; 4] {
        self.allpasses.process(input)
    }

    pub fn output(
        &mut self,
        sends: [Frame; 8],
        dry: Frame,
        feedback: f64,
        damping: [f64; 8],
    ) -> Frame {
        let tail = self.tail.process(sends, dry, feedback, damping);
        let filtered = self.before_decode.process(tail);
        let decoded = filtered.map(|x| x.clamp(-1.0, 1.0).asin());
        self.after_decode.process(decoded)
    }
}

#[cfg(test)]
mod tests {
    use super::Tail;

    #[test]
    fn damping_reads_a_sample_early_without_moving_the_next_tap() {
        let mut tail = Tail {
            lengths: [3; 8],
            ..Tail::default()
        };
        let mut pulse = [[0.0; 2]; 8];
        pulse[0] = [1.0, -1.0];
        for expected in [0.0, 0.0, 0.25, 0.75, 0.0] {
            let output = tail.process(pulse, [0.0; 2], 0.0, [0.25; 8]);
            assert_eq!(output, [expected / 8.0, -expected / 8.0]);
            pulse[0] = [0.0; 2];
        }
    }
}
