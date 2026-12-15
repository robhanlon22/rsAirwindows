//! PocketVerbs · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Menu, Parameter, Precision, noise};

const MODES: Menu = Menu::new(&["Chamber", "Spring", "Tiled", "Room", "Stretch", "Zarathu"]);

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PocketVerbs",
    "rspkvb",
    &[
        Parameter::new("Type", 0.0).menu(MODES),
        Parameter::new("Size", 0.5),
        Parameter::new("Gating", 0.0),
        Parameter::new("Dry/Wet", 0.5),
    ],
);

// Both banks run through stages A to Z. A cursor can reach the maximum
// delay itself, so each line needs exactly one extra slot.
const STAGES: usize = 26;
const Z: usize = STAGES - 1;
use airwindows_dsp::reverb::PRIME_DELAYS as MAX_DELAY;

/// Avoid short common factors in the delay lengths. Preserve the original
/// search order, including resuming at divisor 3 after an increment.
fn delay_length(limit: usize, size: f64) -> usize {
    let mut length = (limit as f64 * size) as usize;
    let mut divisor = 2;
    while divisor <= 70 && length < limit {
        if length != divisor && length.is_multiple_of(divisor) {
            length += 1;
            divisor = 3;
        } else {
            divisor += 1;
        }
    }
    length.min(limit)
}

// Both channels read and write each delay at the same position. Store a
// stereo frame per slot, with independent histories and one shared cursor.
type Frame = [f64; 2];

struct Allpass {
    line: Box<[Frame]>,
    cursor: usize,
    delay: usize,
    history: [Frame; 3],
}

impl Allpass {
    fn new(limit: usize) -> Self {
        Self {
            line: vec![[0.0; 2]; limit + 1].into_boxed_slice(),
            cursor: 1,
            delay: 4,
            history: [[0.0; 2]; 3],
        }
    }

    fn reset(&mut self) {
        self.line.fill([0.0; 2]);
        self.cursor = 1;
        self.delay = 4;
        self.history = [[0.0; 2]; 3];
    }

    fn retune(&mut self, delay: usize) {
        self.delay = delay;
        // Keep the portion the backward read head has yet to play.
        self.line[self.cursor..].fill([0.0; 2]);
    }

    /// Run one allpass and return the two or three taps the mode uses.
    /// Two-tap modes leave tap three untouched across mode changes.
    #[inline]
    fn process<const N: usize>(&mut self, input: Frame) -> [Frame; N] {
        const COEFFICIENT: f64 = 0.6180339887498949;
        // Wrapping zero and shrinking the line both restart at its end.
        let read = self.cursor.wrapping_sub(1).min(self.delay);
        let delayed = self.line[read];
        let write = std::array::from_fn(|ch| input[ch] - delayed[ch] * COEFFICIENT);
        self.line[self.cursor] = write;
        self.cursor = read;
        if N == 3 {
            self.history[2] = self.history[1];
        }
        self.history[1] = self.history[0];
        self.history[0] = std::array::from_fn(|ch| write[ch] * COEFFICIENT + delayed[ch]);
        std::array::from_fn(|i| self.history[i])
    }
}

#[inline]
fn sum<const N: usize>(taps: [Frame; N]) -> Frame {
    std::array::from_fn(|ch| {
        taps[1..]
            .iter()
            .fold(taps[0][ch], |total, tap| total + tap[ch])
    })
}

#[inline]
fn average<const N: usize>(taps: [Frame; N]) -> Frame {
    sum(taps).map(|x| x / N as f64)
}

fn cascade<const N: usize>(stages: &mut [Allpass], mut input: Frame) -> Frame {
    for stage in stages {
        input = average(stage.process::<N>(input));
    }
    input
}

#[derive(Clone, Copy)]
enum Mode {
    Chamber,
    Spring,
    Tiled,
    Room,
    Stretch,
    Zarathustra,
}

struct Controls {
    mode: Mode,
    release: f64,
    mix: f64,
    gain: f64,
}

struct Network {
    first: [Allpass; STAGES],
    second: [Allpass; STAGES],
}

impl Network {
    fn new() -> Self {
        Self {
            first: MAX_DELAY.map(Allpass::new),
            second: MAX_DELAY.map(Allpass::new),
        }
    }

    fn reset(&mut self) {
        for stage in self.first.iter_mut().chain(&mut self.second) {
            stage.reset();
        }
    }

    // Chamber and Tiled share the same feed-forward routing. Selected
    // stages use A's current output in place of their own newest tap.
    fn chamber<const N: usize>(&mut self, input: Frame) -> Frame {
        let a = self.first[0].process::<N>(input);
        let mut sample = average(a);
        for (i, stage) in self.first.iter_mut().enumerate().skip(1) {
            let mut taps = stage.process::<N>(sample);
            if matches!(i, 2 | 4 | 6 | 10 | 12 | 16 | 18 | 22) {
                taps[0] = a[0];
            }
            sample = average(taps);
        }
        for (i, stage) in self.second[..Z].iter_mut().enumerate() {
            let mut taps = stage.process::<N>(sample);
            if matches!(i, 2 | 4 | 10 | 14 | 16 | 20) {
                taps[0] = a[0];
            }
            sample = average(taps);
        }
        sum(self.second[Z].process::<N>(sample))
    }

    fn spring(&mut self, input: Frame) -> Frame {
        // Feed the second bank from first-bank stages Y through C, then
        // A and B in that order. Z outputs just the two preceding taps.
        let mut sample = cascade::<3>(&mut self.first, input);
        let sources = self.first[2..Z].iter().rev().chain(&self.first[..2]);
        for (stage, source) in self.second.iter_mut().zip(sources) {
            let mut taps = stage.process::<3>(sample);
            taps[0] = source.history[0];
            sample = average(taps);
        }
        let [_, previous, oldest] = self.second[Z].process::<3>(sample);
        std::array::from_fn(|ch| previous[ch] + oldest[ch])
    }

    fn room(&mut self, input: Frame, dry: Frame, wetness: f64) -> Frame {
        // Internal tap weights follow the control. Apply the gate only at
        // the final wet/dry mix so the right envelope cannot modulate the left.
        let dryness = 1.0 - wetness;
        // Room uses parallel allpasses. Only A gets the driven input.
        self.first[0].process::<2>(input);
        for stage in &mut self.first[1..] {
            stage.process::<2>(dry);
        }
        self.second[0].process::<2>(dry);
        for (stage, source) in self.second[1..].iter_mut().zip(&self.first) {
            let [now, previous, _] = source.history;
            stage.process::<2>(average([now, previous]));
        }
        // Preserve the summation order across the current and prior taps.
        std::array::from_fn(|ch| {
            let mut result = self.second[1].history[0][ch] * dryness;
            for tap in 0..2 {
                if tap == 1 {
                    result += self.second[1].history[tap][ch] * dryness;
                }
                result += self.second[2].history[tap][ch] * dryness;
                for stage in &self.second[3..Z] {
                    result += stage.history[tap][ch];
                }
                result += self.second[Z].history[tap][ch] * wetness;
            }
            result / (26.0 + wetness * 4.0)
        })
    }

    fn zarathustra(&mut self, input: Frame) -> Frame {
        // Feed Z's delayed tap back to A. Use C's newest tap for the
        // corresponding stage at the start of the second bank.
        let mut taps = self.first[0].process::<3>(input);
        taps[2] = self.first[Z].history[2];
        let sample = cascade::<3>(&mut self.first[1..], average(taps));
        let mut taps = self.second[0].process::<3>(sample);
        taps[0] = self.first[2].history[0];
        let sample = cascade::<3>(&mut self.second[1..Z], average(taps));
        sum(self.second[Z].process::<3>(sample))
    }

    fn process(&mut self, input: Frame, dry: Frame, controls: &Controls) -> Frame {
        match controls.mode {
            Mode::Chamber => self.chamber::<3>(input),
            Mode::Spring => self.spring(input),
            Mode::Tiled => self.chamber::<2>(input),
            Mode::Room => self.room(input, dry, controls.mix),
            Mode::Stretch => {
                let sample = cascade::<2>(&mut self.first, input);
                cascade::<2>(&mut self.second, sample)
            }
            Mode::Zarathustra => self.zarathustra(input),
        }
    }
}

struct State {
    network: Network,
    peak: Frame,
    noise: noise::Stereo,
    size: f64,
    pending: usize,
}

impl Default for State {
    fn default() -> Self {
        Self {
            network: Network::new(),
            peak: [1.0; 2],
            noise: noise::Stereo::default(),
            size: -1.0,
            pending: 0,
        }
    }
}

impl State {
    // Spread room-size changes across 26 blocks, starting at Z.
    fn tune(&mut self, size: f64) {
        if size != self.size {
            self.size = size;
            self.pending = STAGES;
        }
        if self.pending != 0 {
            self.pending -= 1;
            let i = self.pending;
            let delay = delay_length(MAX_DELAY[i], size);
            self.network.first[i].retune(delay);
            self.network.second[i].retune(delay);
        }
    }
}

impl Controls {
    fn new(params: &[f32; 4]) -> Self {
        let mix = f64::from(params[3]);
        Self {
            mode: match MODES.index(params[0]) {
                0 => Mode::Chamber,
                1 => Mode::Spring,
                2 => Mode::Tiled,
                3 => Mode::Room,
                4 => Mode::Stretch,
                _ => Mode::Zarathustra,
            },
            release: 8e-5 * f64::from(params[2]).powf(3.0),
            mix,
            gain: 0.5 + mix * 0.5,
        }
    }

    fn drive(&self, dry: Frame) -> Frame {
        dry.map(|sample| {
            let driven = sample * self.gain;
            let shaped = driven.abs().sin();
            if driven > 0.0 { shaped } else { -shaped }
        })
    }

    fn gate(&self, wet: Frame, dry: Frame, peak: &mut Frame) -> Frame {
        std::array::from_fn(|ch| {
            let mut output = wet[ch];
            let correction = 1.0 - output.abs().cos();
            if output > 0.0 {
                output -= correction;
            } else {
                output += correction;
            }
            output /= self.gain;
            peak[ch] = (peak[ch] - self.release)
                .max((dry[ch] * 2.0).abs())
                .min(1.0);
            let amount = self.mix * peak[ch];
            output * amount + dry[ch] * (1.0 - amount)
        })
    }
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        self.network.reset();
        self.peak = [1.0; 2];
        self.noise = noise::Stereo::default();
        self.size = -1.0;
        self.pending = 0;
    }

    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let controls = Controls::new(params);
        if controls.release == 0.0 {
            self.peak = [1.0; 2];
        }
        self.tune(f64::from(params[1]).powf(2.0) * 1.9 + 0.1);

        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let input = controls.drive(dry);
            let wet = self.network.process(input, dry, &controls);
            let mixed = controls.gate(wet, dry, &mut self.peak);
            [*l, *r] = self.noise.output(mixed, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Kernel, State};

    #[test]
    fn room_gate_is_channel_independent() {
        let mut effect = State::default();
        for precision in [
            airwindows_dsp::Precision::Single,
            airwindows_dsp::Precision::Double,
        ] {
            let mut render = |other: f64, swap: bool| {
                effect.reset();
                let mut signal = [0.25; 1024];
                let mut side = [other; 1024];
                let (left, right) = if swap {
                    (&mut side, &mut signal)
                } else {
                    (&mut signal, &mut side)
                };
                effect.render(precision, 44100.0, &[0.55, 0.5, 1.0, 1.0], left, right);
                signal
            };
            for swap in [false, true] {
                let quiet = render(0.0, swap);
                let loud = render(0.75, swap);
                assert!(quiet.iter().any(|v| v.abs() > 1.0e-4));
                assert!(quiet == loud, "opposite channel changed the gated output");
            }
        }
    }
}
