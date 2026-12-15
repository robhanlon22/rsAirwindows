//! MultiBandDistortion · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, antialias, console, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "MultiBandDistortion",
    "rsmbdt",
    &[
        Parameter::new("Freqcy", 0.5),
        Parameter::new("H Gain", 0.0).linear(0.0, 48.0).unit("dB"),
        Parameter::new("L Gain", 0.0).linear(0.0, 48.0).unit("dB"),
        Parameter::new("H Hard", 0.0),
        Parameter::new("L Hard", 0.0),
        Parameter::new("H Mtrx", 1.0),
        Parameter::new("L Mtrx", 1.0),
        Parameter::new("Stable", 1.0),
        Parameter::new("Output", 0.75)
            .curve(|x| (x - 1.0) * 48.0)
            .unit("dB"),
    ],
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    channels: [Channel; 2],
    bank: usize,
}

struct Band {
    gain: f64,
    threshold: f64,
    hardness: f64,
    level: f64,
}

impl Band {
    fn new(gain: f64, threshold: f64, level: f64) -> Self {
        let hardness = if threshold < 1.0 {
            1.0 / (1.0 - threshold)
        } else {
            1e21
        };
        Self {
            gain: 10_f64.powf(gain * 48.0 / 20.0),
            threshold,
            hardness,
            level,
        }
    }

    fn process(&self, sample: f64) -> f64 {
        let x = sample * self.gain;
        let excess = x.abs() - self.threshold;
        if excess <= 0.0 {
            return x * self.level;
        }
        let phase = (excess * self.hardness).min(1.5707963267949);
        (phase.sin() / self.hardness + self.threshold).copysign(x) * self.level
    }
}

struct Crossover {
    amount: f64,
    low: Band,
    high: Band,
}

impl Crossover {
    fn process(&self, x: f64, bass: &mut f64) -> f64 {
        let treble = console::channel::highpass(x, bass, self.amount);
        self.low.process(*bass) + self.high.process(treble)
    }
}

#[derive(Default)]
struct Channel {
    residual: antialias::Residual,
    midpoint_bass: f64,
    bass: f64,
}

impl Channel {
    fn distortion(&mut self, x: f64, crossover: &Crossover, bank: usize) -> f64 {
        let midpoint = self.residual.midpoint(x);
        let half = crossover.process(midpoint, &mut self.midpoint_bass);
        let full = crossover.process(x, &mut self.bass);
        let earlier = self.residual.push(half - midpoint, bank);
        let current = self.residual.push(full - x, bank);
        current + earlier
    }
}

impl Kernel<9> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 9],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [
            cutoff,
            high_gain,
            low_gain,
            high_hard,
            low_hard,
            high_mix,
            low_mix,
            stable,
            output,
        ] = params.map(f64::from);
        let amount = cutoff.powf(3.0) / math::scale(rate);
        let dry = stable * 0.597;
        let total = high_mix + low_mix + dry;
        let crossover = Crossover {
            amount,
            high: Band::new(high_gain, high_hard, high_mix * total),
            low: Band::new(low_gain, low_hard, low_mix * total),
        };
        let dry = dry * total;
        let trim = 10_f64.powf((output - 1.0) * 48.0 / 20.0);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = std::array::from_fn(|i| {
                let correction = self.channels[i].distortion(input[i], &crossover, self.bank);
                (input[i] * dry + correction) * trim
            });
            self.bank ^= 1;
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
