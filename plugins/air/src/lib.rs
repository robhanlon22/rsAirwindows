//! Air · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Air",
    "rsaiyr",
    &[
        Parameter::new("22K tap", 0.5).linear(-1.0, 1.0),
        Parameter::new("15K tap", 0.5).linear(-1.0, 1.0),
        Parameter::new("11K tap", 0.5).linear(-1.0, 1.0),
        Parameter::new("filters Q", 0.0),
        Parameter::new("Output Level", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    channels: [Channel; 2],
}

#[derive(Default)]
struct Pair {
    previous: f64,
    even: f64,
    odd: f64,
    add_even: bool,
}

impl Pair {
    fn process(&mut self, x: f64, level: f64, damping: f64) -> f64 {
        let delta = self.previous - x;
        self.previous = x;
        let correction = if self.add_even {
            self.even += delta;
            self.odd -= delta;
            self.even * level
        } else {
            self.odd += delta;
            self.even -= delta;
            self.odd * level
        };
        self.odd = (self.odd - (self.odd - self.even) / 256.0) / damping;
        self.even = (self.even - (self.even - self.odd) / 256.0) / damping;
        self.add_even = !self.add_even;
        correction
    }
}

#[derive(Default)]
struct Channel {
    high: Pair,
    low: [Pair; 2],
    triplet: [f64; 3],
    history: [f64; 2],
    phase: usize,
}

impl Channel {
    fn process(&mut self, x: f64, [high, middle, low]: [f64; 3], damping: f64) -> f64 {
        let delta = self.history[1] - x;
        self.history = [x, self.history[0]];
        self.triplet[self.phase] += delta;
        self.triplet[(self.phase + 2) % 3] -= delta;
        let mut correction = self.triplet[self.phase] * middle;
        self.triplet = self.triplet.map(|v| v / damping);
        self.phase = (self.phase + 1) % 3;
        let bank = usize::from(self.high.add_even);
        correction += self.low[bank].process(x, low, damping);
        correction += self.high.process(x, high, damping);
        x + correction
    }
}

impl Kernel<6> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [high, middle, low, q, pad, wet] = params.map(f64::from);
        let intensity = |x: f64| -(x * 2.0 - 1.0).powf(3.0);
        let levels = [
            intensity(high) * 2.0,
            intensity(middle),
            intensity(low) / 2.0,
        ];
        let damping = 2.1 - q;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let processed =
                std::array::from_fn(|i| self.channels[i].process(input[i], levels, damping) * pad);
            let output = math::mix(input, processed, wet);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
