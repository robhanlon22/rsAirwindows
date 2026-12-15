//! BassAmp · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::console::curve::drive_curve;
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BassAmp",
    "rsbasa",
    &[
        Parameter::new("High", 0.75),
        Parameter::new("Dry", 0.0),
        Parameter::new("Dub", 0.75),
        Parameter::new("Sub", 0.0),
    ],
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    channels: [Channel; 2],
    bank: usize,
    resonator: usize,
}

#[derive(Default)]
struct Channel {
    history: [f64; 6],
    crossover: [[f64; 3]; 2],
    difference: f64,
    head: [f64; 3],
    sub: [f64; 3],
    negative: bool,
    octave: bool,
    dc: [f64; 26],
}

impl Channel {
    fn midpoint(&mut self, x: f64) -> f64 {
        let [a, b, c, d, e, f] = self.history;
        self.history.rotate_right(1);
        self.history[0] = x;
        (x + a + b * (-0.646) + c * 0.311 + d * (-0.093) + e * 0.057 + f * (-0.023)) / 2.0
    }

    fn drive(&mut self, x: f64, bank: usize, amount: f64, gain: f64) -> (f64, f64) {
        let half = self.midpoint(x);
        let split = &mut self.crossover[bank];
        let half_high = highpass(split, half, amount);
        let high = highpass(split, x, amount);
        let low = (x - high) + (half - half_high);
        let half_dry = x * 0.114 + half * 0.886;
        let half_change = (drive_curve(half_high, gain) - half_dry) / 2.0;
        self.difference =
            (drive_curve(high, gain) - x) / 2.0 + half_change - self.difference * 0.122;
        (x + self.difference, low)
    }

    fn sub_octave(&mut self, bump: f64) -> f64 {
        if bump > 0.0 && self.negative {
            self.octave = !self.octave;
        }
        self.negative = bump <= 0.0;
        if self.octave { bump.abs() } else { -bump.abs() }
    }
}

fn highpass(stages: &mut [f64], x: f64, amount: f64) -> f64 {
    let mut high = x;
    let mut removed = 0.0;
    for stage in stages {
        *stage = *stage * (1.0 - amount) + high * amount;
        removed += *stage;
        high -= *stage;
    }
    x - removed
}

struct Resonance {
    gain: f64,
    frequency: f64,
}

impl Resonance {
    fn new(level: f64, scale: f64) -> Self {
        let gain = level * 0.1;
        Self {
            gain,
            frequency: (gain + 0.0001) / scale,
        }
    }

    fn process(&self, history: &mut [f64; 3], x: f64, phase: usize, weights: [f64; 3]) -> f64 {
        // The first frame primes the crossover without driving a resonator.
        if phase != 0 {
            let index = phase - 1;
            history[index] += x * self.gain;
            math::cubic_feedback(&mut history[index], self.frequency);
            history[index] =
                weights[0] * history[0] + weights[1] * history[1] + weights[2] * history[2];
        }
        history[0] + history[1] + history[2]
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [high, dry, dub, sub] = params.map(f64::from);
        let scale = math::scale(rate);
        let gain = (high * 3.0).powf(2.0);
        let dub = dub * 1.3;
        let sub = sub / 2.0;
        let head = Resonance::new(dub, scale);
        let octave = Resonance::new(sub, scale);
        let floor = if precision.is_single() {
            1.18e-37
        } else {
            1.18e-43
        };
        for (l, r) in left.iter_mut().zip(right) {
            let input = [*l, *r];
            let seeds = [self.noise.left, self.noise.right];
            let random = f64::from(seeds[0]) / noise::UINT_MAX * 0.0555;
            // Split the crossfeed between the two other phases. Giving both
            // the full weight turns even the denormal floor into audible bass.
            let mut weights = [random * 0.5; 3];
            if self.resonator != 0 {
                weights[self.resonator - 1] = 1.0 - random;
            }
            let output = std::array::from_fn(|i| {
                let channel = &mut self.channels[i];
                let x = if input[i].abs() < floor {
                    f64::from(seeds[i]) * floor
                } else {
                    input[i]
                };
                let (driven, bass) = channel.drive(x, self.bank, 0.344 / scale, gain);
                let bump = head.process(&mut channel.head, bass, self.resonator, weights);
                let lower = channel.sub_octave(bump);
                let sub_bump = octave.process(&mut channel.sub, lower, self.resonator, weights);
                let low = x * dry + bump * (dub * 0.2) + sub_bump * (sub * 0.3);
                highpass(&mut channel.dc, driven * high + low, 1.4e-6 / scale)
            });
            self.bank ^= 1;
            self.resonator = self.resonator % 3 + 1;
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resonators_do_not_amplify_silence() {
        let defaults = std::array::from_fn(|i| DESCRIPTOR.params[i].default);
        for precision in [Precision::Double, Precision::Single] {
            for params in [defaults, [1.0; 4]] {
                let mut state = State::default();
                let mut peak = 0.0_f64;
                for _ in 0..192 {
                    let mut left = [0.0; 1024];
                    let mut right = [0.0; 1024];
                    state.render(precision, 44_100.0, &params, &mut left, &mut right);
                    for x in left.iter().chain(&right) {
                        assert!(x.is_finite());
                        peak = peak.max(x.abs());
                    }
                }
                assert!(peak < 1e-12, "{precision:?} {params:?} peak {peak}");
            }
        }
    }
}
