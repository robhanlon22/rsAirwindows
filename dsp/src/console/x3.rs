//! Three four-band EQ passes surround a compressor and a tape stage.
//! Stereo links the detector across channels. Each mono instance uses
//! its own signed detector and the original, stronger EQ curve.
use super::Timing;
use super::strip::{self, Transfer};

#[derive(Debug)]
struct Compression {
    attack: Timing,
    release: f64,
    threshold: f64,
    dry: f64,
    compress: bool,
    bypass: bool,
    limit: f64,
}
impl Compression {
    fn new(scale: f64, [threshold, attack, release, mix]: [f64; 4], previous: &Levels) -> Self {
        let (attack, release) = Timing::compressor(scale, attack, release);
        // The threshold and dry mix latch once per block. The detector limit
        // starts at unity again until the next control cycle completes.
        Self {
            attack,
            release,
            threshold: previous.threshold,
            dry: previous.dry,
            compress: mix > 0.499999,
            bypass: threshold > 0.9999 || previous.threshold <= 0.0,
            limit: 1.0,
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

#[derive(Debug, Default)]
struct Smoother {
    slots: [[f64; 4]; 14],
    phase: f64,
}
impl Smoother {
    fn levels(&self) -> Levels {
        Levels::from_values(self.slots.map(|slot| slot[3]))
    }

    fn advance(&mut self, settings: &mut Settings) -> Levels {
        if settings.smoothing.tick(&mut self.phase) {
            strip::latch(self.slots.as_flattened_mut());
            for (slot, target) in self.slots.iter_mut().zip(settings.targets.values()) {
                slot[0] = target;
            }
            settings.compression.limit = settings.targets.threshold.sqrt();
        }
        strip::interpolate(self.slots.as_flattened_mut(), self.phase, false);
        self.levels()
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

#[derive(Debug, Default)]
struct Compressor {
    phase: f64,
    points: [f64; 3],
    envelope: f64,
    sum: f64,
    gain: f64,
}
impl Compressor {
    fn detect(&mut self, level: f64, settings: &Compression) {
        let control = level.min(settings.limit * self.gain * 0.6180339887498949);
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

    fn process<const N: usize>(&mut self, input: [f64; N], settings: &Compression) -> [f64; N] {
        if settings.bypass {
            return input;
        }
        let threshold = settings.threshold;
        let scaled = input.map(|x| {
            if settings.compress {
                x * (self.gain / threshold)
            } else {
                x / threshold
            }
        });
        let level = if N == 1 {
            scaled[0]
        } else {
            scaled[0].abs().max(scaled[1].abs())
        };
        self.detect(level, settings);
        let dry = settings.dry;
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
struct Pole {
    angle: f64,
    position: f64,
}
impl Pole {
    fn filter(&mut self, input: f64, frequency: f64) -> f64 {
        self.angle = self.angle * (1.0 - frequency) + (input - self.position) * frequency;
        let prediction = (self.position + self.angle * frequency) * (1.0 - frequency);
        let output = prediction + input * frequency;
        self.position = prediction + output * frequency;
        output
    }
}

#[derive(Debug, Default)]
struct Filter {
    poles: [Pole; 28],
    active: bool,
}
impl Filter {
    fn bypass(&mut self) {
        if self.active {
            *self = Self::default();
        }
    }

    fn highpass(&mut self, mut sample: f64, frequency: f64, count: usize) -> f64 {
        if frequency <= 0.0 {
            self.bypass();
            return sample;
        }
        self.active = true;
        let mut low = sample;
        for pole in &mut self.poles[..count] {
            low = pole.filter(low, frequency);
            sample -= low * (1.0 / count as f64);
        }
        sample
    }

    fn lowpass(&mut self, mut sample: f64, frequency: f64, count: usize) -> f64 {
        if frequency >= 1.0 {
            self.bypass();
            return sample;
        }
        self.active = true;
        for pole in &mut self.poles[..count] {
            sample = pole.filter(sample, frequency);
        }
        sample
    }
}

#[derive(Debug, Default)]
struct Channel {
    transfer: Transfer,
    eq: [Equalizer; 3],
    highpass: Filter,
    lowpass: Filter,
}
impl Channel {
    fn input(&mut self, mut sample: f64, levels: &Levels, settings: &Settings) -> f64 {
        if settings.mode > 0.5 {
            sample = self.transfer.decode(sample, settings.mode, false);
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
            x = self.transfer.encode(x, settings.mode, false);
        }
        x
    }
}

#[derive(Debug)]
pub struct Strip<const N: usize> {
    smoother: Smoother,
    compressor: Compressor,
    channels: [Channel; N],
}

impl<const N: usize> Default for Strip<N> {
    fn default() -> Self {
        Self {
            smoother: Default::default(),
            compressor: Default::default(),
            channels: std::array::from_fn(|_| Channel::default()),
        }
    }
}

impl<const N: usize> Strip<N> {
    pub fn settings(&self, rate: f64, controls: &[f32; 20], output: [f64; 2]) -> Settings {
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
            lowpass: lowpass.max(0.002).powf(scale),
            highpass: highpass.powf(scale + 2.0),
            output,
        };
        let poles = |q: f64| ((q * 3.0).powf(3.0) + 1.0) as usize;
        Settings {
            targets,
            smoothing: Timing::smoothing(scale, smooth),
            crossovers: [top, middle, bottom].map(|x| Timing::new(x / scale)),
            compression: Compression::new(
                scale,
                [threshold, attack, release, mix],
                &self.smoother.levels(),
            ),
            input: input * 2.0,
            mode,
            tape: tape >= 0.0001,
            low_poles: poles(low_q),
            high_poles: poles(high_q),
        }
    }

    pub fn process(&mut self, frame: [f64; N], settings: &mut Settings) -> [f64; N] {
        let levels = self.smoother.advance(settings);
        let input = std::array::from_fn(|i| self.channels[i].input(frame[i], &levels, settings));
        let processed: [f64; N] = self.compressor.process(input, &settings.compression);
        std::array::from_fn(|i| {
            self.channels[i].output(processed[i], &levels, settings, levels.output[i])
        })
    }
}
