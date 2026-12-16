//! Three four-band EQ passes surround a compressor and a tape stage.
//! Stereo links the detector across channels. Each mono instance uses
//! its own detector and the original, stronger EQ curve.
use super::Timing;
use super::strip::{ControlHistory, Correction, Transfer};
use crate::filters::angle::{VariableCut, cutoffs};

#[derive(Debug)]
struct Compression {
    attack: Timing,
    release: f64,
    compress: bool,
    bypass: bool,
}

impl Compression {
    fn new(scale: f64, [threshold, attack, release, mix]: [f64; 4]) -> Self {
        let (attack, release) = Timing::compressor(scale, attack, release);
        Self {
            attack,
            release,
            compress: mix > 0.499999,
            bypass: threshold > 0.9999,
        }
    }
}

#[derive(Debug)]
struct Levels {
    gain: [f64; 4],
    width: [f64; 3],
    threshold: f64,
    dry: f64,
    tape: f64,
    lowpass: f64,
    highpass: f64,
    output: [f64; 2],
}
impl Levels {
    fn values(&self) -> [f64; 14] {
        let [high, upper, lower, low] = self.gain;
        let [a, b, c] = self.width;
        [
            high,
            upper,
            lower,
            low,
            a,
            b,
            c,
            self.threshold,
            self.dry,
            self.tape,
            self.lowpass,
            self.highpass,
            self.output[0],
            self.output[1],
        ]
    }
    fn from_values(values: [f64; 14]) -> Self {
        let [
            high,
            upper,
            lower,
            low,
            a,
            b,
            c,
            threshold,
            dry,
            tape,
            lowpass,
            highpass,
            left,
            right,
        ] = values;
        Self {
            gain: [high, upper, lower, low],
            width: [a, b, c],
            threshold,
            dry,
            tape,
            lowpass,
            highpass,
            output: [left, right],
        }
    }
}

#[derive(Debug)]
pub struct Settings {
    targets: Levels,
    smoothing: Timing,
    crossovers: [Timing; 3],
    compression: Compression,
    input: f64,
    mode: f64,
    tape: bool,
    low_poles: usize,
    high_poles: usize,
}

#[derive(Debug)]
struct Smoother {
    slots: [ControlHistory; 14],
    phase: f64,
}
impl Smoother {
    fn new(initial: &Levels) -> Self {
        Self {
            slots: initial.values().map(ControlHistory::new),
            phase: 0.0,
        }
    }

    fn advance(&mut self, settings: &Settings) -> Levels {
        if settings.smoothing.tick(&mut self.phase) {
            for (slot, target) in self.slots.iter_mut().zip(settings.targets.values()) {
                slot.latch(target);
            }
        }
        for slot in &mut self.slots {
            slot.interpolate(self.phase);
        }
        Levels::from_values(self.slots.map(ControlHistory::output))
    }
}

#[derive(Debug, Default)]
struct Crossover {
    phase: f64,
    sum: f64,
    points: [f64; 3],
}
impl Crossover {
    fn lowpass(&mut self, input: f64, timing: Timing, width: f64) -> f64 {
        self.sum += input * timing.step;
        if timing.tick(&mut self.phase) {
            self.points.rotate_left(1);
            self.points[2] = self.sum * (0.5 - timing.step * 0.082);
            self.sum = 0.0;
        }
        let t = self.phase;
        let [old, mid, new] = self.points;
        let mut low = mid + old * (1.0 - t) * (1.0 - t);
        low += mid * 2.0 * (1.0 - t) * t + new * t * t;
        low * width
    }
}

#[derive(Debug, Default)]
struct Equalizer([Crossover; 3]);
impl Equalizer {
    fn process(&mut self, input: f64, timing: [Timing; 3], levels: &Levels) -> f64 {
        let upper = self.0[0].lowpass(input, timing[0], levels.width[0]);
        let lower = self.0[1].lowpass(upper, timing[1], levels.width[1]);
        let bass = self.0[2].lowpass(lower, timing[2], levels.width[2]);
        let [a, b, c, d] = levels.gain;
        (input - upper) * a + (upper - lower) * b + (lower - bass) * c + bass * d
    }
}

#[derive(Debug)]
struct Compressor {
    phase: f64,
    points: [f64; 3],
    envelope: f64,
    sum: f64,
    gain: f64,
}
// The first frame sees the previous gain before the detector updates it.
impl Default for Compressor {
    fn default() -> Self {
        Self {
            gain: 1.0,
            phase: 0.0,
            points: [0.0; 3],
            envelope: 0.0,
            sum: 0.0,
        }
    }
}

impl Compressor {
    fn detect(&mut self, level: f64, threshold: f64, settings: &Compression) {
        let control = level.min(threshold.sqrt() * self.gain * 0.6180339887498949);
        self.envelope = (self.envelope - settings.release).max(control);
        self.sum += self.envelope * settings.attack.step;
        if settings.attack.tick(&mut self.phase) {
            self.points.rotate_left(1);
            self.points[2] = std::mem::take(&mut self.sum);
        }
        let [old, mid, new] = self.points;
        let t = self.phase;
        let value = mid + old * (1.0 - t) * (1.0 - t) + mid * 2.0 * (1.0 - t) * t + new * t * t;
        self.gain = 1.0 - value.min(0.9999);
    }

    fn process<const N: usize>(
        &mut self,
        input: [f64; N],
        settings: &Compression,
        levels: &Levels,
    ) -> [f64; N] {
        if settings.bypass {
            if self.phase != 0.0 || self.points != [0.0; 3] {
                self.detect(0.0, levels.threshold, settings);
            }
            return input;
        }
        // Keep the detector, gain reduction and mix on the same sample clock.
        let threshold = levels.threshold;
        let scaled = input.map(|x| {
            if settings.compress {
                x * (self.gain / threshold)
            } else {
                x / threshold
            }
        });
        let level = if N == 1 {
            scaled[0].abs()
        } else {
            scaled[0].abs().max(scaled[1].abs())
        };
        self.detect(level, threshold, settings);
        let dry = levels.dry;
        let wet = 1.0 - dry;
        std::array::from_fn(|i| {
            let signal = if settings.compress {
                scaled[i] * wet * self.gain * threshold
            } else {
                scaled[i] / (0.1 + threshold) * wet / self.gain
            };
            crate::clip::soft_saturate(signal) + input[i] * dry * (1.0 - self.gain * wet)
        })
    }
}

#[derive(Debug, Default)]
struct Channel {
    transfer: Transfer,
    eq: [Equalizer; 3],
    highpass: VariableCut,
    lowpass: VariableCut,
}
impl Channel {
    fn input(&mut self, mut sample: f64, levels: &Levels, settings: &Settings) -> f64 {
        if settings.mode > 0.5 {
            sample = self.transfer.decode(sample, settings.mode, Correction::Raw);
        }
        self.eq[0].process(sample * settings.input, settings.crossovers, levels)
    }

    fn output(&mut self, input: f64, levels: &Levels, settings: &Settings, gain: f64) -> f64 {
        let mut x = self.eq[1].process(input, settings.crossovers, levels);
        if settings.tape {
            x = self.transfer.tape(x * levels.tape);
        }
        x = self.eq[2].process(x, settings.crossovers, levels);
        x = self
            .highpass
            .highpass(x, levels.highpass, settings.high_poles);
        x = self.lowpass.lowpass(x, levels.lowpass, settings.low_poles);
        x *= gain;
        if settings.mode <= 0.5 {
            x = self.transfer.encode(x, settings.mode, Correction::Raw);
        }
        x
    }
}

#[derive(Debug)]
pub struct Strip<const N: usize> {
    smoother: Option<Smoother>,
    compressor: Compressor,
    channels: [Channel; N],
}

impl<const N: usize> Default for Strip<N> {
    fn default() -> Self {
        Self {
            smoother: None,
            compressor: Compressor::default(),
            channels: std::array::from_fn(|_| Channel::default()),
        }
    }
}

impl<const N: usize> Strip<N> {
    pub fn reset(&mut self) {
        self.smoother = None;
        self.compressor = Compressor::default();
        for channel in &mut self.channels {
            channel.transfer = Transfer::default();
            channel.eq = Default::default();
            channel.highpass.reset();
            channel.lowpass.reset();
        }
    }

    pub fn settings(rate: f64, controls: &[f32; 20], output: [f64; 2]) -> Settings {
        let [
            high,
            upper,
            lower,
            low,
            treble,
            high_mid,
            low_mid,
            bass,
            rest @ ..,
        ] = controls.map(f64::from);
        let [
            threshold,
            attack,
            release,
            mix,
            input,
            mode,
            smooth,
            tape,
            filters @ ..,
        ] = rest;
        let [lowpass, low_q, highpass, high_q] = filters;
        let scale = crate::math::scale(rate);
        let [a, b, c, d] = [treble - 0.3, high_mid - 0.5, low_mid - 0.7, bass - 0.9];
        let top = 0.75 + a * 0.25;
        let bottom = 0.25 + d * 0.25;
        let middle = (top + bottom + b + c) * 0.25;
        let [lowpass, highpass] = cutoffs(lowpass, highpass, scale);
        let targets = Levels {
            gain: [high, upper, lower, low].map(|x| {
                let gain = (x + 0.5).powf(3.0);
                if N == 1 {
                    (gain + 2.0) * 0.3333333
                } else {
                    (gain + 3.0) * 0.25
                }
            }),
            width: [b - a, c - b, d - c].map(|width| 0.84 + width * 0.1666666),
            threshold: (threshold + 0.6180339887498949).powf(2.0) * 1.618033988749895,
            dry: (1.0 - (mix - 0.5).abs() * 2.0).powf(1.618033988749895),
            tape: tape * 3.0 + 1.0,
            lowpass,
            highpass,
            output,
        };
        let poles = |q: f64| ((q * 3.0).powf(3.0) + 1.0) as usize;
        Settings {
            targets,
            smoothing: Timing::smoothing(scale, smooth),
            crossovers: [top, middle, bottom].map(|x| Timing::new(x / scale)),
            compression: Compression::new(scale, [threshold, attack, release, mix]),
            input: input * 2.0,
            mode,
            tape: tape >= 0.0001,
            low_poles: poles(low_q),
            high_poles: poles(high_q),
        }
    }

    pub fn process(&mut self, frame: [f64; N], settings: &Settings) -> [f64; N] {
        let smoother = self
            .smoother
            .get_or_insert_with(|| Smoother::new(&settings.targets));
        let levels = smoother.advance(settings);
        let input = std::array::from_fn(|i| self.channels[i].input(frame[i], &levels, settings));
        let processed: [f64; N] = self
            .compressor
            .process(input, &settings.compression, &levels);
        std::array::from_fn(|i| {
            self.channels[i].output(processed[i], &levels, settings, levels.output[i])
        })
    }
}
