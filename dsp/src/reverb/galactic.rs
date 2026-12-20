//! Galactic and Chamber use the same three rows of four stereo delays.
//! Their clocks, feedback routing and delay length mappings are distinct.
use super::{RoomTap, delay::fractional_tap, four::diffuse};
use std::{
    array,
    f64::consts::{FRAC_PI_2, TAU},
};

type Frame = [f64; 2];
type Lengths = [[usize; 4]; 3];

fn galactic_lengths(size: f64) -> Lengths {
    [
        [3407.0, 1823.0, 859.0, 331.0],
        [4801.0, 2909.0, 1153.0, 461.0],
        [7607.0, 4217.0, 2269.0, 1597.0],
    ]
    .map(|row| row.map(|length| (length * size) as usize))
}

pub fn chamber_lengths(mut longest: usize, ratio: f64) -> Lengths {
    // Each length is truncated before deriving the next. The longest four
    // form the last row visited by the audio.
    let [last, middle, first] = array::from_fn(|_| {
        array::from_fn(|_| {
            let length = longest;
            longest = (length as f64 * ratio) as usize;
            length
        })
    });
    [first, middle, last]
}

#[derive(Debug)]
pub struct Tank {
    stages: [[RoomTap; 4]; 3],
    feedback: [Frame; 4],
}

impl Tank {
    pub fn new(maximum: Lengths) -> Self {
        Self {
            stages: maximum.map(|row| row.map(RoomTap::new)),
            feedback: [[0.0; 2]; 4],
        }
    }

    pub fn chamber2() -> Self {
        Self {
            stages: array::from_fn(|_| array::from_fn(|_| RoomTap::recall(9900))),
            feedback: [[0.; 2]; 4],
        }
    }

    pub fn reset(&mut self) {
        for line in self.stages.iter_mut().flatten() {
            line.reset();
        }
        self.feedback = [[0.0; 2]; 4];
    }

    pub fn smooth_feedback(&mut self, previous: &mut [Frame; 4], amount: f64) {
        for (feedback, last) in self.feedback.iter_mut().zip(previous) {
            *feedback = array::from_fn(|ch| feedback[ch] * (1.0 - amount) + last[ch] * amount);
            *last = *feedback;
        }
    }

    pub fn cross_feedback(&mut self, taps: &[usize]) {
        for &tap in taps {
            self.feedback[tap].swap(0, 1);
        }
    }

    pub fn process(&mut self, input: Frame, lengths: &Lengths, regen: f64) -> Frame {
        let mut taps = self
            .feedback
            .map(|pair| array::from_fn(|ch| input[ch] + pair[ch] * regen));
        let mut output = [0.0; 2];
        for (r, stage) in self.stages.iter_mut().enumerate() {
            for (i, delay) in stage.iter_mut().enumerate() {
                taps[i] = delay.push(taps[i], lengths[r][i]);
            }
            for (ch, sample) in output.iter_mut().enumerate() {
                let values = taps.map(|pair| pair[ch]);
                let [a, b, c, d] = values;
                *sample = (a + b + c + d) / 8.0;
                for (pair, mixed) in taps.iter_mut().zip(diffuse(values)) {
                    pair[ch] = mixed;
                }
            }
        }
        self.feedback = taps;
        output
    }
}

/// Read the stereo predelay a quarter cycle apart with a new drift speed
/// each time the oscillator wraps. Only slots 0 through 256 are addressed.
#[derive(Debug)]
pub struct Vibrato {
    history: [Frame; 257],
    write: usize,
    drift: Drift,
}

#[derive(Debug)]
pub struct Drift {
    phase: f64,
    speed: f64,
}

const START_PHASE: f64 = 3.0;
// Start at the lower bound used for subsequent cycles. The original
// starts a million times faster and can skip the entire first swing.
const START_SPEED: f64 = 0.4294967295;

impl Default for Drift {
    fn default() -> Self {
        Self {
            phase: START_PHASE,
            speed: START_SPEED,
        }
    }
}
impl Drift {
    pub fn offsets(&mut self, drift: f64, random: u32) -> Frame {
        self.phase += self.speed * drift;
        if self.phase > TAU {
            self.phase = 0.;
            self.speed = START_SPEED + f64::from(random) * 6.18e-11;
        }
        [self.phase, self.phase + FRAC_PI_2].map(|p| (p.sin() + 1.) * 127.)
    }
}

impl Default for Vibrato {
    fn default() -> Self {
        Self {
            history: [[0.0; 2]; 257],
            write: 1,
            drift: Drift::default(),
        }
    }
}

impl Vibrato {
    fn reset(&mut self) {
        self.history.fill([0.; 2]);
        self.write = 1;
        self.drift = Drift::default();
    }

    pub fn process(&mut self, input: Frame, drift: f64, random: u32) -> Frame {
        let offsets = self.drift.offsets(drift, random);
        self.history[self.write] = input;
        self.write = (self.write + 1) % self.history.len();
        array::from_fn(|ch| {
            let offset = offsets[ch];
            let (position, fraction) = fractional_tap(self.write, offset);
            let first = self.history[position % self.history.len()][ch];
            let second = self.history[(position + 1) % self.history.len()][ch];
            first * (1.0 - fraction) + second * fraction
        })
    }
}

/// The two Galactic rooms use a cubic dry law.
#[derive(Debug, Default)]
pub struct Dry;
impl<const N: usize> crate::resample::Direct<N> for Dry {
    fn direct(input: [f64; 2], settings: &[f32; N]) -> [f64; 2] {
        let gain = (1. - f64::from(settings[N - 1])).powf(3.);
        input.map(|x| x * gain)
    }
}

pub fn lowpass(memory: &mut Frame, input: Frame, amount: f64) -> Frame {
    *memory = array::from_fn(|ch| crate::math::one_pole(memory[ch], input[ch], amount));
    *memory
}

#[derive(Debug)]
pub struct Settings {
    lengths: Lengths,
    regen: f64,
    attenuate: f64,
    lowpass: f64,
    drift: f64,
    pub wet: f64,
}

impl Settings {
    pub fn new(params: [f32; 5]) -> Self {
        let [replace, brightness, detune, bigness, mix] = params.map(f64::from);
        let regen = 0.0625 + (1.0 - replace) * 0.0625;
        Self {
            lengths: galactic_lengths(bigness * 1.77 + 0.1),
            regen,
            attenuate: (1.0 - regen / 0.125) * 1.333,
            lowpass: (1.00001 - (1.0 - brightness)).powf(2.0),
            drift: detune.powf(3.0) * 0.001,
            wet: 1.0 - (1.0 - mix).powf(3.0),
        }
    }
}

/// Vibrato and tone filters run at the design rate. Galactic3 also
/// samples the tank at the rate selected by its DownRez control.
#[derive(Debug)]
pub struct Galactic {
    vibrato: Vibrato,
    random: crate::noise::Stereo,
    input: Frame,
    tank: Tank,
    output: Frame,
}

impl Default for Galactic {
    fn default() -> Self {
        Self {
            vibrato: Vibrato::default(),
            random: Default::default(),
            input: [0.0; 2],
            tank: Tank::new(galactic_lengths(1.87)),
            output: [0.0; 2],
        }
    }
}

impl Galactic {
    pub fn reset(&mut self) {
        self.vibrato.reset();
        self.random = Default::default();
        self.input = [0.0; 2];
        self.tank.reset();
        self.output = [0.0; 2];
    }

    pub fn input(&mut self, dry: Frame, settings: &Settings) -> Frame {
        let send = dry.map(|x| x * settings.attenuate);
        let modulated = self.vibrato.process(send, settings.drift, self.random.left);
        self.random.advance();
        lowpass(&mut self.input, modulated, settings.lowpass)
    }

    pub fn tick(&mut self, input: Frame, settings: &Settings) -> Frame {
        let output = self.tank.process(input, &settings.lengths, settings.regen);
        self.tank.cross_feedback(&[0, 1, 2, 3]);
        output
    }

    pub fn filter(&mut self, frame: Frame, settings: &Settings) -> Frame {
        lowpass(&mut self.output, frame, settings.lowpass)
    }
}

#[cfg(test)]
mod tests {
    use super::{Tank, chamber_lengths};

    #[test]
    fn chamber_truncates_each_tap_before_scaling_the_next_and_plays_short_rows_first() {
        assert_eq!(
            chamber_lengths(100, 0.75),
            [[9, 6, 4, 3], [31, 23, 17, 12], [100, 75, 56, 42]]
        );
    }

    #[test]
    fn chamber2_crosses_only_alternating_returns_after_three_delay_stages() {
        let lengths = [[1; 4]; 3];
        let mut tank = Tank::new(lengths);
        assert_eq!(tank.process([1.0, 0.0], &lengths, 0.0), [0.0; 2]);
        for _ in 0..2 {
            assert_eq!(tank.process([0.0; 2], &lengths, 0.0), [0.0; 2]);
        }
        assert_eq!(tank.process([0.0; 2], &lengths, 0.0), [2.0, 0.0]);
        tank.cross_feedback(&[0, 2]);
        assert_eq!(
            tank.feedback,
            [[0.0, -8.0], [-8.0, 0.0], [0.0, -8.0], [-8.0, 0.0]]
        );
        tank.reset();
        assert_eq!(tank.feedback, [[0.0; 2]; 4]);
    }
}
