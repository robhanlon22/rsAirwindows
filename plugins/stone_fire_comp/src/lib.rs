//! StoneFireComp · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "StoneFireComp",
    "rsstfc",
    &[
        Parameter::new("Fire Th", 1.0),
        Parameter::new("Attack", 0.5),
        Parameter::new("Release", 0.5),
        Parameter::new("Fire", 0.5),
        Parameter::new("StoneTh", 1.0),
        Parameter::new("Attack", 0.5),
        Parameter::new("Release", 0.5),
        Parameter::new("Stone", 0.5),
        Parameter::new("Range", 0.5),
        Parameter::new("Ratio", 1.0),
    ],
);

use airwindows_dsp::linked::pop::{Compression, Compressor};
#[derive(Default)]
struct Crossover {
    history: [f64; 3],
    slew: [f64; 3],
    acceleration: [f64; 2],
    jerk: f64,
    estimate: f64,
    gain: f64,
}
impl Crossover {
    fn split(&mut self, x: f64, cutoff: f64) -> f64 {
        let input = x * (1.0 - cutoff) * 0.777;
        let [a, b, c] = self.history;
        for (previous, delta) in
            self.slew
                .iter_mut()
                .zip([a - input * (1.0 - cutoff), b - a, c - b])
        {
            *previous = (*previous + delta) * 0.5;
        }
        let [first, second, third] = self.slew;
        let [low, high] = &mut self.acceleration;
        *high = (*high + (third - second)) * 0.5;
        *low = (*low + (second - first)) * 0.5;
        self.jerk = (self.jerk + (*high - *low)) * 0.5;
        self.estimate = (self.estimate + (a + second + self.jerk)) * 0.5;
        self.gain =
            ((self.gain + (input - self.estimate).abs() * cutoff * 8.0) * 0.5).min(cutoff * 0.5);
        self.estimate += input * (1.0 - (0.68 + cutoff * 0.157));
        let next = self.gain * self.estimate + (1.0 - self.gain) * input;
        self.history = [next.clamp(-1.0, 1.0), a, b];
        self.estimate * 0.777
    }
}
struct Band {
    settings: Compression,
    trim: f64,
}
impl Band {
    fn new(threshold: f32, attack: f32, release: f32, trim: f32, scale: f64) -> Self {
        Self {
            settings: Compression::new(threshold, attack, release, scale),
            trim: (f64::from(trim) * 2.0).powf(3.0),
        }
    }
    fn compress(&self, samples: [f64; 2], compressor: &mut Compressor, ratio: f64) -> [f64; 2] {
        let gain = compressor.gains(samples, &self.settings);
        std::array::from_fn(|i| {
            samples[i] * ((1.0 - ratio) * self.trim.min(1.0) + gain[i] * ratio * self.trim)
        })
    }
}
#[derive(Default)]
struct State {
    crossover: [Crossover; 2],
    fire: Compressor,
    stone: Compressor,
    noise: noise::Stereo,
}
impl Kernel<10> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[fire, fa, fr, ft, stone, sa, sr, st, range, ratio] = params;
        let scale = math::scale(sample_rate);
        let high = Band::new(fire, fa, fr, ft, scale);
        let low = Band::new(stone, sa, sr, st, scale);
        let cutoff = 1.0 - f64::from(range).powf(2.0) / scale;
        let ratio = 1.0 - (1.0 - f64::from(ratio)).powf(2.0);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let stone = std::array::from_fn(|i| self.crossover[i].split(dry[i], cutoff));
            let fire = std::array::from_fn(|i| dry[i] - stone[i]);
            let high = high.compress(fire, &mut self.fire, ratio);
            let low = low.compress(stone, &mut self.stone, ratio);
            [*l, *r] = self
                .noise
                .output([low[0] + high[0], low[1] + high[1]], precision);
        }
    }
}
