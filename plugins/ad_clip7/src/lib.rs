//! ADClip7 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Menu, Parameter, Precision, clip, math, noise};

const MODES: Menu = Menu::new(&["Normal", "Atten", "Clips"]);

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ADClip7",
    "rsadcr",
    &[
        Parameter::new("Boost", 0.0).linear(0.0, 18.0).unit("dB"),
        Parameter::new("Soften", 0.5),
        Parameter::new("Enhance", 0.5),
        Parameter::new("Mode", 0.0).menu(MODES),
    ],
);

const SPAN: usize = 11020;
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
    bass: [usize; 2],
}
struct Channel {
    history: Box<[f32]>,
    previous: f64,
    ceiling: f64,
    low: f64,
    filters: [f64; 2],
}
impl Default for Channel {
    fn default() -> Self {
        Self {
            history: vec![0.0; SPAN * 2 + 1].into_boxed_slice(),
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
    fn reset(&mut self) {
        self.history.fill(0.0);
        self.previous = 0.0;
        self.ceiling = 0.99;
        self.low = 0.0;
        self.filters = [0.0; 2];
    }
    fn treble(&self, cursor: usize, s: &Settings) -> f64 {
        let mut high = 0.0;
        for (offset, sign) in s.treble.into_iter().zip([-1.0, 1.0, -1.0]) {
            let index = cursor + offset as usize;
            let fraction = offset.fract();
            let [a, b, c] = [
                self.history[index],
                self.history[index + 1],
                self.history[index + 2],
            ];
            high += sign * f64::from(a) * (1.0 - fraction);
            high += sign * f64::from(b);
            high += sign * f64::from(c) * fraction;
            high -= sign * f64::from((a - b - (b - c)) / 50.0);
            high *= s.adjust;
        }
        signed_sine(high, 1.0 - s.softness)
    }
    fn bass(&mut self, cursor: usize, s: &Settings) {
        if s.enhance {
            for (offset, sign) in s.bass.into_iter().zip([-1.0, 1.0]) {
                self.low *= s.subs;
                for tap in TAPS {
                    self.low += sign * f64::from(self.history[cursor + offset + tap]);
                }
                self.low *= s.subs;
            }
        }
        self.low = signed_sine(self.low, s.softness);
        for filter in &mut self.filters {
            *filter = *filter * (1.0 - s.calibration) + self.low * s.calibration;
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
    fn process(&mut self, input: f64, cursor: usize, s: &Settings) -> f64 {
        let mut x = input * s.gain;
        let excess = (x.abs() - self.ceiling).max(0.0);
        self.history[cursor] = excess as f32;
        self.history[cursor + SPAN] = excess as f32;
        let high = if s.enhance {
            self.treble(cursor, s)
        } else {
            0.0
        };
        self.bass(cursor, s);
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
        output.clamp(-self.ceiling, self.ceiling)
    }
}
#[derive(Default)]
struct State {
    channels: [Channel; 2],
    cursor: usize,
    noise: noise::Stereo,
}
impl Kernel<4> for State {
    fn reset(&mut self) {
        for channel in &mut self.channels {
            channel.reset();
        }
        self.cursor = 0;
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
        let overallscale = math::scale(sample_rate);
        let fp_old: f64 = 0.6180339887498949;
        let fp_new: f64 = 1.0 - fp_old;
        let input_gain = f64::powf(10.0, f64::from(control_boost) * 18.0 / 20.0);
        let softness = f64::from(control_soften) * fp_new;

        let lift = 0.307 * f64::from(control_enhance);
        let calibration = 0.796 * f64::from(control_enhance) / 53.0;
        let high = 1.84 * overallscale;
        let low = 612.0 * overallscale;
        let settings = Settings {
            gain: input_gain,
            softness,
            mode: MODES.index(control_mode) + 1,
            enhance: lift > 0.0,
            adjust: lift.powf(3.0) * 0.416,
            calibration,
            subs: 0.81 + calibration * 2.0,
            treble: [high * 2.7, high * 1.9, high],
            bass: [low as usize, (low * 2.0) as usize],
        };
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let frame =
                std::array::from_fn(|i| self.channels[i].process(dry[i], self.cursor, &settings));
            self.cursor = self.cursor.checked_sub(1).unwrap_or(SPAN);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
