//! PocketVerbs · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, math, noise,
    reverb::{ReverseAllpass, STAGE_DELAYS},
};
use metadata::MODES;

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect =
    airwindows_dsp::ramp::Continuous<State, 4, 0b1010, airwindows_dsp::ramp::Reversible<0b10>>;

const STAGES: usize = STAGE_DELAYS.len();
const Z: usize = STAGES - 1;

// The upward search resumes at divisor 3 after each increment. The
// original lengths are intentionally only approximately prime. Compute
// all candidates at compile time, including those needed at startup.
const MAX_DELAY: usize = STAGE_DELAYS[0];
static LENGTHS: [u16; MAX_DELAY + 1] = {
    assert!(MAX_DELAY <= u16::MAX as usize);
    let mut lengths = [0; MAX_DELAY + 1];
    let mut start = 1;
    while start <= MAX_DELAY {
        let mut length = start;
        let mut divisor = 2;
        while divisor <= 70 && length < MAX_DELAY {
            if length != divisor && length.is_multiple_of(divisor) {
                length += 1;
                divisor = 3;
            } else {
                divisor += 1;
            }
        }
        lengths[start] = length as u16;
        start += 1;
    }
    lengths
};

fn delay_length(limit: usize, size: f64) -> usize {
    let start = (limit as f64 * size) as usize;
    usize::from(LENGTHS[start.min(limit)]).min(limit)
}

// Both channels read and write each delay at the same position. Store a
// stereo frame per slot, with independent histories and one shared cursor.
type Frame = [f64; 2];

const COEFFICIENT: f64 = 0.6180339887498949;

trait Line {
    fn scatter(&mut self, input: Frame) -> Frame;
}

impl Line for ReverseAllpass {
    #[inline]
    fn scatter(&mut self, input: Frame) -> Frame {
        self.process(input, COEFFICIENT)
    }
}

// Only a single read point and a proposed send per line are needed
// to evaluate a second routing. The delay storage is never copied.
#[derive(Clone)]
struct Trial {
    returning: Frame,
    input: Frame,
}

impl Line for Trial {
    #[inline]
    fn scatter(&mut self, input: Frame) -> Frame {
        self.input = input;
        std::array::from_fn(|i| {
            let old = self.returning[i];
            (input[i] - old * COEFFICIENT) * COEFFICIENT + old
        })
    }
}

#[derive(Clone)]
struct Allpass<L = ReverseAllpass> {
    line: L,
    history: [Frame; 2],
}

impl Allpass {
    fn new(limit: usize) -> Self {
        Self {
            line: ReverseAllpass::new(limit, limit),
            history: [[0.0; 2]; 2],
        }
    }

    fn reset(&mut self) {
        self.line.reset();
        self.history = [[0.0; 2]; 2];
    }

    fn trial(&self) -> Allpass<Trial> {
        Allpass {
            line: Trial {
                returning: self.line.peek(),
                input: [0.; 2],
            },
            history: self.history,
        }
    }
}

impl<L: Line> Allpass<L> {
    /// The three-tap modes use the new output and both saved samples.
    #[inline]
    fn process<const N: usize>(&mut self, input: Frame) -> [Frame; N] {
        let current = self.line.scatter(input);
        let saved = [current, self.history[0]];
        let previous = std::mem::replace(&mut self.history, saved);
        std::array::from_fn(|i| if i == 0 { current } else { previous[i - 1] })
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

fn cascade<const N: usize>(stages: &mut [Allpass<impl Line>], mut input: Frame) -> Frame {
    for stage in stages {
        input = average(stage.process::<N>(input));
    }
    input
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Chamber,
    Spring,
    Tiled,
    Room,
    Stretch,
    Zarathustra,
}

#[derive(Clone, Copy)]
struct Controls {
    mode: Mode,
    mix: f64,
    gain: f64,
}

#[derive(Clone)]
struct Network<L = ReverseAllpass> {
    first: [Allpass<L>; STAGES],
    second: [Allpass<L>; STAGES],
    z_feedback: Frame,
}

impl Network {
    fn set_delay(&mut self, stage: usize, size: f64) {
        let delay = delay_length(STAGE_DELAYS[stage], size);
        self.first[stage].line.retune(delay);
        self.second[stage].line.retune(delay);
    }

    fn new() -> Self {
        Self {
            first: STAGE_DELAYS.map(Allpass::new),
            second: STAGE_DELAYS.map(Allpass::new),
            z_feedback: [0.; 2],
        }
    }

    fn reset(&mut self) {
        self.z_feedback = [0.; 2];
        for stage in self.first.iter_mut().chain(&mut self.second) {
            stage.reset();
        }
    }

    // Only on a Type change, evaluate both routings from one history.
    // Blend the sends as well as the return so today's transition
    // cannot introduce a second edge when the recording comes back.
    #[inline(never)]
    fn transition(
        &mut self,
        input: Frame,
        dry: Frame,
        controls: Controls,
        target: Mode,
        mix: f64,
    ) -> Frame {
        let mut a = Network {
            first: self.first.each_ref().map(Allpass::trial),
            second: self.second.each_ref().map(Allpass::trial),
            z_feedback: self.z_feedback,
        };
        let mut b = a.clone();
        let first = a.process(input, dry, &controls);
        let second = b.process(
            input,
            dry,
            &Controls {
                mode: target,
                ..controls
            },
        );
        self.z_feedback = a.z_feedback;
        for (bank, from, to) in [
            (&mut self.first, &a.first, &b.first),
            (&mut self.second, &a.second, &b.second),
        ] {
            for i in 0..STAGES {
                let send = math::mix(from[i].line.input, to[i].line.input, mix);
                bank[i].process::<2>(send);
            }
        }
        math::mix(first, second, mix)
    }
}

impl<L: Line> Network<L> {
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
            let [now, previous] = source.history;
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

    fn zarathustra(&mut self, input: Frame, feedback: Frame) -> Frame {
        // Feed Z's delayed tap back to A. Use C's newest tap for the
        // corresponding stage at the start of the second bank.
        let mut taps = self.first[0].process::<3>(input);
        taps[2] = feedback;
        let sample = cascade::<3>(&mut self.first[1..], average(taps));
        let mut taps = self.second[0].process::<3>(sample);
        taps[0] = self.first[2].history[0];
        let sample = cascade::<3>(&mut self.second[1..Z], average(taps));
        sum(self.second[Z].process::<3>(sample))
    }

    fn process(&mut self, input: Frame, dry: Frame, controls: &Controls) -> Frame {
        // Only Zarathu reads Z three frames back. Advance this tap in
        // every mode so a mode change cannot feed old audio back to A.
        let feedback = std::mem::replace(&mut self.z_feedback, self.first[Z].history[1]);
        match controls.mode {
            Mode::Chamber => self.chamber::<3>(input),
            Mode::Spring => self.spring(input),
            Mode::Tiled => self.chamber::<2>(input),
            Mode::Room => self.room(input, dry, controls.mix),
            Mode::Stretch => {
                let sample = cascade::<2>(&mut self.first, input);
                cascade::<2>(&mut self.second, sample)
            }
            Mode::Zarathustra => self.zarathustra(input, feedback),
        }
    }
}

// Size maps to 0.1 through 1.0 after the delay limit. Zero marks a
// new or reset network. Later changes update one stage per sample.
#[derive(Default)]
struct Tuning {
    size: f64,
    next: usize,
    pending: usize,
}

impl Tuning {
    fn set_size(&mut self, network: &mut Network, control: f32) {
        let size = (f64::from(control).powf(2.0) * 1.9 + 0.1).min(1.0);
        if self.size == size {
            return;
        }
        if self.size == 0.0 {
            // Both banks must be tuned before writing the first sample.
            for stage in 0..STAGES {
                network.set_delay(stage, size);
            }
        } else {
            // Keep our place if the next change arrives mid-sweep.
            self.pending = STAGES;
        }
        self.size = size;
    }

    #[inline]
    fn next_stage(&mut self) -> Option<usize> {
        if self.pending == 0 {
            return None;
        }
        let stage = Z - self.next;
        self.pending -= 1;
        self.next = (self.next + 1) % STAGES;
        Some(stage)
    }
}

struct Tank {
    network: Network,
    noise: noise::Stereo,
    tuning: Tuning,
    mode: airwindows_dsp::ramp::Crossfade<Mode>,
}

impl Default for Tank {
    fn default() -> Self {
        Self {
            network: Network::new(),
            noise: noise::Stereo::default(),
            tuning: Tuning::default(),
            mode: Default::default(),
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

    fn decode(&self, wet: Frame) -> Frame {
        std::array::from_fn(|ch| {
            let mut output = wet[ch];
            let correction = 1.0 - output.abs().cos();
            if output > 0.0 {
                output -= correction;
            } else {
                output += correction;
            }
            output / self.gain
        })
    }
}

impl Kernel<4> for Tank {
    fn reset(&mut self) {
        self.network.reset();
        self.noise = noise::Stereo::default();
        self.tuning = Tuning::default();
        self.mode = Default::default();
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
        self.tuning.set_size(&mut self.network, params[1]);

        for (l, r) in left.iter_mut().zip(right) {
            if let Some(stage) = self.tuning.next_stage() {
                self.network.set_delay(stage, self.tuning.size);
            }
            let dry = self.noise.input(*l, *r);
            let input = controls.drive(dry);
            let (mode, target, mix) = self.mode.advance(controls.mode, 44100.);
            let wet = if target == mode {
                self.network
                    .process(input, dry, &Controls { mode, ..controls })
            } else {
                self.network
                    .transition(input, dry, Controls { mode, ..controls }, target, mix)
            };
            let mixed = controls.decode(wet);
            [*l, *r] = self.noise.output(mixed, precision);
        }
    }
}

// Gating follows each channel's original level. Keep the attack at
// host bandwidth and move the dry/wet balance after reconstruction.
struct State {
    tank: airwindows_dsp::resample::Serial<Tank, 4, 44100>,
    gate: airwindows_dsp::delay::History<(Frame, Frame), 256>,
    peak: Frame,
    gating: airwindows_dsp::ramp::Switch,
    rate: f64,
}
impl Default for State {
    fn default() -> Self {
        Self {
            tank: Default::default(),
            gate: Default::default(),
            peak: [1.; 2],
            gating: Default::default(),
            rate: 0.,
        }
    }
}
impl Kernel<4> for State {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            tank: airwindows_dsp::Kernel::prepared(c),
            gate: Default::default(),
            peak: [1.; 2],
            gating: Default::default(),
            rate: 0.,
        }
    }
    fn reset(&mut self) {
        self.tank.reset();
        self.gate.reset();
        self.peak = [1.; 2];
        self.gating = Default::default();
        self.rate = 0.;
    }
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        const BLOCK: usize = 32;
        let release = 8e-5 * f64::from(params[2]).powf(3.) * (44100. / rate);
        let mix = f64::from(params[3]);
        let lag = airwindows_dsp::resample::latency::<44100>(rate) as usize;
        if rate != self.rate {
            self.gate.reset();
            self.rate = rate;
        }
        for (l, r) in left.chunks_mut(BLOCK).zip(right.chunks_mut(BLOCK)) {
            let mut dry = [([0.; 2], [0.; 2]); BLOCK];
            for (out, (&x, &y)) in dry.iter_mut().zip(l.iter().zip(r.iter())) {
                let frame = [x, y];
                // Gating zero bypasses the envelope. Preserve its
                // attack on a quick return and release only after
                // the ungated signal is fully audible.
                let level = self.gating.advance(release > 0., rate);
                if level == 0. {
                    self.peak = [1.; 2];
                }
                let amount = std::array::from_fn(|ch| {
                    self.peak[ch] = (self.peak[ch] - release)
                        .max((frame[ch] * 2.).abs())
                        .min(1.);
                    mix * (self.peak[ch] * level + (1. - level))
                });
                self.gate.push((frame, amount));
                *out = self.gate.at(lag);
            }
            self.tank.render(precision, rate, params, l, r);
            for ((x, y), (frame, amount)) in l.iter_mut().zip(r).zip(dry) {
                let wet = [*x, *y];
                [*x, *y] =
                    std::array::from_fn(|ch| wet[ch] * amount[ch] + frame[ch] * (1. - amount[ch]));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Kernel, State};

    #[test]
    fn every_mode_advances_the_feedback_tap_before_zarathu() {
        for mode in [0., 0.2, 0.4, 0.6, 0.8, 1.] {
            let mut network = super::Network::new();
            let controls = super::Controls::new(&[mode, 0., 0., 1.]);
            let mut frames = [[0.; 2]; 3];
            for i in 0..8 {
                let input = [0.125 * f64::from(i + 1), -0.25];
                network.process(input, input, &controls);
                frames.rotate_left(1);
                frames[2] = network.first[super::Z].history[0];
                assert_eq!(network.z_feedback, frames[0], "mode {mode}, frame {i}");
            }
            assert_ne!(frames[0], [0.; 2]);
            network.reset();
            assert_eq!(network.z_feedback, [0.; 2]);
            assert_eq!(network.first[super::Z].history, [[0.; 2]; 2]);
        }
    }

    #[test]
    fn switching_to_zarathu_cannot_recall_the_previous_room() {
        for precision in [
            airwindows_dsp::Precision::Single,
            airwindows_dsp::Precision::Double,
        ] {
            let mut state = State::default();
            let mut render = |mode, l: &mut [f64], r: &mut [f64]| {
                state.render(precision, 44100., &[mode, 0., 0., 1.], l, r);
            };
            render(0.6, &mut [0.5], &mut [0.]);
            render(0., &mut [0.; 2], &mut [0.; 2]);
            for _ in 0..64 {
                render(0.6, &mut [0.; 1024], &mut [0.; 1024]);
            }
            for block in 0..12 {
                let mut l = [0.; 1024];
                let mut r = l;
                render(1., &mut l, &mut r);
                for x in l.into_iter().chain(r) {
                    assert!(x.abs() < 1e-6, "block {block}, sample {x}");
                }
            }
        }
    }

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

    #[test]
    fn delay_table_matches_the_original_divisor_search() {
        for limit in super::STAGE_DELAYS {
            for start in 1..=limit {
                let size = (start as f64 + 0.5) / limit as f64;
                let mut length = start;
                let mut divisor = 2;
                while divisor <= 70 {
                    if length != divisor && length.is_multiple_of(divisor) {
                        length += 1;
                        divisor = 2;
                    }
                    divisor += 1;
                }
                assert_eq!(super::delay_length(limit, size), length.min(limit));
            }
        }
    }

    #[test]
    fn rapid_size_changes_cannot_starve_later_stages() {
        let mut state = super::Tank::default();
        state.tuning.set_size(&mut state.network, 1.);
        assert_eq!(state.tuning.next_stage(), None);
        for n in 0..super::STAGES {
            state.tuning.set_size(&mut state.network, n as f32 / 100.);
            assert_eq!(state.tuning.next_stage(), Some(super::Z - n));
        }
        for i in (1..super::STAGES).rev() {
            assert_eq!(state.tuning.next_stage(), Some(i));
        }
        assert_eq!(state.tuning.next_stage(), None);
    }
}
