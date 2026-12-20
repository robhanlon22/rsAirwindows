//! MultiBandDistortion · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, antialias, console, noise};

impl airwindows_dsp::resample::Direct<9> for State {
    fn direct(input: [f64; 2], p: &[f32; 9]) -> [f64; 2] {
        let [_, _, _, _, _, high, low, stable, output] = p.map(f64::from);
        let dry = stable * 0.597;
        let scale = dry * (high + low + dry) * 10_f64.powf((output - 1.) * 48. / 20.);
        input.map(|x| x * scale)
    }
}
type Clocked = airwindows_dsp::resample::Calibrated<State, 9>;
type Smoothed = airwindows_dsp::ramp::Continuous<
    Clocked,
    9,
    { u64::MAX },
    airwindows_dsp::ramp::Reversible<{ u64::MAX }, 2000>,
>;
airwindows_dsp::plugin!(stereo, Smoothed, metadata::METADATA);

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
        _rate: f64,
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
        let amount = cutoff.powf(3.0);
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
            let input = self.noise.high_gain_input(*l, *r);
            let output = std::array::from_fn(|i| {
                let correction = self.channels[i].distortion(input[i], &crossover, self.bank);
                (input[i] * dry + correction) * trim
            });
            self.bank ^= 1;
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
