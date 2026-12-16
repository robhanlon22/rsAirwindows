//! BassAmp · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    bass::{
        Subsonic,
        resonance::{Octave, Phase},
        subtract_low,
    },
    console::curve::drive_curve,
    math, noise,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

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
    octave: Octave,
    dc: Subsonic,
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
        let half_high = subtract_low(half, split, amount, 0.);
        let high = subtract_low(x, split, amount, 0.);
        let low = (x - high) + (half - half_high);
        let half_dry = x * 0.114 + half * 0.886;
        let half_change = (drive_curve(half_high, gain) - half_dry) / 2.0;
        self.difference =
            (drive_curve(high, gain) - x) / 2.0 + half_change - self.difference * 0.122;
        (x + self.difference, low)
    }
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

    fn process(&self, history: &mut [f64; 3], x: f64, phase: Option<&Phase>) -> f64 {
        if self.gain < math::NEAR_DC {
            for value in history.iter_mut() {
                *value = math::release_near_dc(*value, self.gain);
            }
        }
        if let Some(phase) = phase {
            phase.drive(history, x * self.gain, self.frequency);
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
            // Prime the crossover on the first frame.
            let phase = self.resonator.checked_sub(1).map(|i| Phase::new(i, random));
            let output = std::array::from_fn(|i| {
                let channel = &mut self.channels[i];
                let x = if input[i].abs() < floor {
                    f64::from(seeds[i]) * floor
                } else {
                    input[i]
                };
                channel
                    .dc
                    .release(x, scale, [&mut channel.head, &mut channel.sub]);
                let (driven, bass) = channel.drive(x, self.bank, 0.344 / scale, gain);
                let bump = head.process(&mut channel.head, bass, phase.as_ref());
                channel.octave.track(bump);
                let lower = channel.octave.rectify(bump);
                let sub_bump = octave.process(&mut channel.sub, lower, phase.as_ref());
                let low = x * dry + bump * (dub * 0.2) + sub_bump * (sub * 0.3);
                channel.dc.remove(driven * high + low, 1.4e-6 / scale, 0.)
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
