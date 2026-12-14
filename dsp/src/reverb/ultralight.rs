//! Four-lane feedback network used by the first two Ultralight reverbs.
//! Each delay advances one cursor for the stereo pair.

use std::{array, ops::Range};

type Frame = [f32; 2];
type Lanes = [Frame; 4];

pub(crate) struct Delay {
    samples: Box<[Frame]>,
    write: usize,
}

impl Delay {
    pub(crate) fn new(maximum: usize) -> Self {
        Self {
            samples: vec![[0.0; 2]; maximum + 1].into_boxed_slice(),
            write: 1,
        }
    }

    pub(crate) fn reset(&mut self) {
        self.samples.fill([0.0; 2]);
        self.write = 1;
    }

    pub(crate) fn push(&mut self, frame: Frame, length: usize) -> Frame {
        self.samples[self.write] = frame;
        self.write = if self.write >= length {
            0
        } else {
            self.write + 1
        };
        self.samples[self.write]
    }

    // When automation shortens a delay beyond the current cursor, the
    // all-pass reads one ring length back before push wraps the cursor to zero.
    fn read_ahead(&self, length: usize) -> Frame {
        let next = if self.write >= length {
            self.write - length
        } else {
            self.write + 1
        };
        self.samples[next]
    }

    pub(crate) fn allpass(&mut self, input: Frame, length: usize) -> Frame {
        let delayed = self.read_ahead(length);
        let write = array::from_fn(|ch| input[ch] - delayed[ch] * 0.5);
        let output = self.push(write, length);
        array::from_fn(|ch| write[ch] * 0.5 + output[ch])
    }

    fn excite(&mut self, input: Frame, feedback: Frame, furnished: bool) -> Frame {
        let length = self.samples.len() - 1;
        if !furnished {
            return self.push(array::from_fn(|ch| input[ch] + feedback[ch]), length);
        }
        // Here the feedback enters between the two halves of the all-pass.
        let delayed = self.read_ahead(length);
        let write = array::from_fn(|ch| {
            let sample = (f64::from(input[ch]) - f64::from(delayed[ch]) * 0.5) as f32;
            sample + feedback[ch]
        });
        let output = self.push(write, length);
        array::from_fn(|ch| write[ch] * 0.5 + output[ch])
    }
}

fn sum([a, b, c, d]: Lanes) -> Frame {
    array::from_fn(|ch| a[ch] + b[ch] + c[ch] + d[ch])
}

fn diffuse(lanes: Lanes) -> Lanes {
    let total = sum(lanes);
    lanes.map(|frame| array::from_fn(|ch| frame[ch] * 2.0 + (-total[ch])))
}

pub(crate) struct Room {
    delays: [[Delay; 4]; 4],
    feedback: Lanes,
    low_pass: Lanes,
    high_pass: Lanes,
}

impl Room {
    pub(crate) fn new(lengths: [[usize; 4]; 4]) -> Self {
        Self {
            delays: lengths.map(|row| row.map(Delay::new)),
            feedback: [[0.0; 2]; 4],
            low_pass: [[0.0; 2]; 4],
            high_pass: [[0.0; 2]; 4],
        }
    }

    pub(crate) fn reset(&mut self) {
        for line in self.delays.iter_mut().flatten() {
            line.reset();
        }
        self.feedback = [[0.0; 2]; 4];
        self.low_pass = [[0.0; 2]; 4];
        self.high_pass = [[0.0; 2]; 4];
    }

    /// Return the unscaled sum so each output path can keep its precision.
    pub(crate) fn process(&mut self, input: Frame, decay: f32, furnished: usize) -> Frame {
        let mut taps = array::from_fn(|lane| {
            let feedback = self.feedback[lane].map(|x| x * decay);
            self.delays[0][lane].excite(input, feedback, lane < furnished)
        });
        for row in &mut self.delays[1..] {
            taps = diffuse(taps);
            for (tap, line) in taps.iter_mut().zip(row) {
                *tap = line.push(*tap, line.samples.len() - 1);
            }
        }
        self.feedback = diffuse(taps);
        sum(taps)
    }

    // Each version uses different lane ranges and applies the two filters
    // in a different order. Inactive histories retain their last values.
    pub(crate) fn damp_highs(&mut self, lanes: Range<usize>) {
        for lane in lanes {
            for ch in 0..2 {
                let sample = &mut self.feedback[lane][ch];
                *sample = (*sample + self.low_pass[lane][ch]) * 0.5;
                self.low_pass[lane][ch] = *sample;
            }
        }
    }

    pub(crate) fn damp_lows(&mut self, lanes: Range<usize>, memory: f32, amount: f32) {
        for lane in lanes {
            for ch in 0..2 {
                let history = &mut self.high_pass[lane][ch];
                *history *= memory;
                self.feedback[lane][ch] -= *history * amount;
                *history += self.feedback[lane][ch];
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortening_an_allpass_preserves_the_pre_wrap_read() {
        let mut delay = Delay::new(5);
        let storage = delay.samples.as_ptr();
        for x in [1.0, 2.0, 3.0, 4.0] {
            delay.push([x, -x], 5);
        }
        // Cursor 5 reads slot 3, writes slot 5, then wraps to slot 0.
        assert_eq!(delay.allpass([6.0, -6.0], 2), [2.25, -2.25]);
        assert_eq!(delay.write, 0);
        delay.reset();
        assert_eq!(delay.samples.as_ptr(), storage);
        assert_eq!(delay.write, 1);
        assert_eq!(delay.allpass([0.0; 2], 2), [0.0; 2]);
    }
}
