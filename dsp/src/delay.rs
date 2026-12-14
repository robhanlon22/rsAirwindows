//! Linearly interpolated sample delay shared by SampleDelay and SampleUndelay.

use crate::noise;

// Longest setting at 192 kHz is 100 ms plus 100 samples. Keep both interpolation
// points even at the upper limit. The old 16,380-sample cap clipped the dial.
const CAPACITY: usize = 19_200 + 100 + 2;

pub(crate) struct Tap {
    offset: usize,
    fraction: f64,
    wet: f64,
    dry: f64,
}

impl Tap {
    pub(crate) fn new(samples: f64, fraction: f64, wet: f64) -> Self {
        Self {
            offset: (samples.floor() as usize).min(CAPACITY - 2),
            fraction,
            wet,
            dry: 1.0 - wet.abs(),
        }
    }
}

pub(crate) struct Line {
    history: Box<[f64]>,
    write: usize,
    seed: u32,
}

impl Line {
    pub(crate) fn new(seed: u32) -> Self {
        Self {
            history: vec![0.0; CAPACITY].into_boxed_slice(),
            write: 0,
            seed,
        }
    }

    pub(crate) fn reset(&mut self, seed: u32) {
        self.history.fill(0.0);
        self.write = 0;
        self.seed = seed;
    }

    pub(crate) fn process(&mut self, sample: f64, tap: &Tap, precision: crate::Precision) -> f64 {
        let input = noise::denormal(sample, self.seed);
        self.history[self.write] = input;
        let index = (self.write + CAPACITY - tap.offset) % CAPACITY;
        let older = (index + CAPACITY - 1) % CAPACITY;
        let delayed =
            self.history[index] * (1.0 - tap.fraction) + self.history[older] * tap.fraction;
        self.write = (self.write + 1) % CAPACITY;
        let mut output = delayed * tap.wet + input * tap.dry;
        noise::xorshift(&mut self.seed);
        if precision.is_single() {
            noise::dither(&mut output, self.seed, 5.5e-36);
        }
        output
    }
}
