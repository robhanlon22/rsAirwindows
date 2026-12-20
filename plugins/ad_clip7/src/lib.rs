//! ADClip7 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, clip, delay::History, math, noise};
use metadata::MODES;

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 4, 0b11>, metadata::METADATA);

// The last bass tap spans 1224 + 127 design ticks at any rate.
// Keep a host-rate history shared by the two adjacent clip spacings.
const HISTORY: usize = 8192;
const TAPS: [usize; 32] = [
    127, 113, 109, 107, 103, 101, 97, 89, 83, 79, 73, 71, 67, 61, 59, 53, 47, 43, 41, 37, 31, 29,
    23, 19, 17, 13, 11, 7, 5, 3, 2, 1,
];
struct Settings {
    gain: f64,
    softness: f64,
    mode: usize,
    enhance: bool,
    adjust: f64,
    calibration: f64,
    subs: f64,
    treble: [f64; 3],
}
struct Channel {
    previous: f64,
    ceiling: f64,
    low: f64,
    filters: [f64; 2],
}
impl Default for Channel {
    fn default() -> Self {
        Self {
            previous: 0.0,
            ceiling: 0.99,
            low: 0.0,
            filters: [0.0; 2],
        }
    }
}
fn signed_sine(x: f64, gain: f64) -> f64 {
    let magnitude = (x.abs() * gain).sin();
    if x > 0.0 { magnitude } else { -magnitude }
}
impl Channel {
    fn treble(&self, s: &Settings, taps: &Window, channel: usize) -> f64 {
        let mut high = 0.0;
        for (offset, sign) in s.treble.into_iter().zip([-1.0, 1.0, -1.0]) {
            let index = offset as usize;
            let fraction = offset.fract();
            let [a, b, c] = std::array::from_fn(|i| taps.treble[index - 1 + i][channel]);
            high += sign * f64::from(a) * (1.0 - fraction);
            high += sign * f64::from(b);
            high += sign * f64::from(c) * fraction;
            high -= sign * f64::from((a - b - (b - c)) / 50.0);
            high *= s.adjust;
        }
        signed_sine(high, 1.0 - s.softness)
    }
    fn bass(&mut self, s: &Settings, taps: &Window, channel: usize) {
        if !s.enhance {
            // The input weights are zero. Only the second filter reaches
            // Clips and feeds the next frame when Enhance reopens.
            self.filters = self.filters.map(math::release);
            self.low = signed_sine(self.filters[1], 1.) * 2.;
            return;
        }
        for (bank, sign) in taps.bass.iter().zip([-1.0, 1.0]) {
            self.low *= s.subs;
            for sample in bank {
                self.low += sign * f64::from(sample[channel]);
            }
            self.low *= s.subs;
        }
        self.low = signed_sine(self.low, s.softness);
        for filter in &mut self.filters {
            *filter = math::one_pole(*filter, self.low, s.calibration);
            self.low = signed_sine(*filter, 1.0);
        }
        self.low *= 2.0;
    }
    fn limit(&mut self, x: f64, softness: f64) -> f64 {
        if x.abs() > self.ceiling && self.ceiling > 0.9 {
            self.ceiling -= 0.01;
        }
        if self.ceiling < 0.99 {
            self.ceiling += 1e-5;
        }
        self.previous = clip::soften_pair(self.previous, x, self.ceiling, softness, || {}).1;
        self.previous
    }
    fn process(&mut self, input: f64, s: &Settings, taps: &Window, channel: usize) -> [f64; 2] {
        let mut x = input * s.gain;
        let excess = (x.abs() - self.ceiling).max(0.0);
        let high = if s.enhance {
            self.treble(s, taps, channel)
        } else {
            0.
        };
        self.bass(s, taps, channel);
        if s.enhance {
            x += high * (1.0 - (x * (1.0 - s.softness)).abs());
            x += self.low * (1.0 - (x * s.softness).abs());
        }
        let limited = self.limit(x, s.softness);
        let output = match s.mode {
            2 => limited / s.gain,
            3 => excess + high + self.low,
            _ => limited,
        };
        [output.clamp(-self.ceiling, self.ceiling), excess]
    }
}
type Frame = [f32; 2];
type Excess = History<Frame, HISTORY>;

#[derive(Clone, Copy, Default)]
struct Tap {
    age: usize,
    fraction: f64,
}

impl Tap {
    fn new(ticks: usize, scale: f64) -> Self {
        let age = ticks as f64 * scale;
        // All taps are older than the current input. Age zero in the
        // history is the previous host sample until we commit below.
        Self {
            age: age as usize - 1,
            fraction: age.fract(),
        }
    }

    fn read(self, history: &Excess) -> Frame {
        let a = history.at(self.age);
        if self.fraction == 0. {
            return a;
        }
        let b = history.at(self.age + 1);
        // Interpolate magnitudes without creating negative overshoot.
        std::array::from_fn(|i| {
            let x = f64::from(a[i]);
            (x + (f64::from(b[i]) - x) * self.fraction) as f32
        })
    }
}

#[derive(Default)]
struct Window<T = Frame> {
    treble: [T; 6],
    bass: [[T; 32]; 2],
}
impl Window<Tap> {
    fn prepare(rate: f64) -> Self {
        let scale = math::scale(rate);
        Self {
            treble: std::array::from_fn(|i| Tap::new(i + 1, scale)),
            bass: [612, 1224].map(|base| TAPS.map(|n| Tap::new(base + n, scale))),
        }
    }

    fn read(&self, history: &Excess) -> Window {
        Window {
            treble: self.treble.map(|tap| tap.read(history)),
            bass: self.bass.map(|bank| bank.map(|tap| tap.read(history))),
        }
    }
}

#[derive(Default)]
struct State {
    history: Excess,
    taps: Window<Tap>,
    rate: f64,
    channels: clip::Timed<[Channel; 2], 4, false>,
    noise: noise::Stereo,
}
impl Kernel<4> for State {
    fn reset(&mut self) {
        self.history.reset();
        self.channels = Default::default();
        self.rate = 0.;
        self.noise = Default::default();
    }
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_boost, control_soften, control_enhance, control_mode] = params;
        if self.rate != sample_rate {
            self.history.reset();
            self.rate = sample_rate;
            self.taps = Window::prepare(sample_rate);
            self.channels.prepare(sample_rate);
        }
        let fp_old: f64 = 0.6180339887498949;
        let fp_new: f64 = 1.0 - fp_old;
        let input_gain = f64::powf(10.0, f64::from(control_boost) * 18.0 / 20.0);
        let softness = f64::from(control_soften) * fp_new;

        let lift = 0.307 * f64::from(control_enhance);
        let calibration = 0.796 * f64::from(control_enhance) / 53.0;
        let high = 1.84;
        let settings = Settings {
            gain: input_gain,
            softness,
            mode: MODES.index(control_mode) + 1,
            enhance: lift > 0.0,
            adjust: lift.powf(3.0) * 0.416,
            calibration,
            subs: 0.81 + calibration * 2.0,
            treble: [high * 2.7, high * 1.9, high],
        };
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let taps = if settings.enhance {
                self.taps.read(&self.history)
            } else {
                Window::default()
            };
            let [a, b, excess_l, excess_r] = self.channels.process_frame(|[a, b]| {
                let [l, over_l] = a.process(dry[0], &settings, &taps, 0);
                let [r, over_r] = b.process(dry[1], &settings, &taps, 1);
                [l, r, over_l, over_r]
            });
            // Leave room for a - 2b + c in the Float32 treble taps.
            self.history
                .push([excess_l, excess_r].map(|x| x.min(f64::from(f32::MAX) * 0.5) as f32));
            [*l, *r] = self.noise.output([a, b], precision);
        }
    }
}
