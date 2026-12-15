//! IronOxideClassic2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision,
    filters::{Coefficients, Lowpass, limits::Direct},
    math, noise, resample,
    tape::{self, Oxide},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "IronOxideClassic2",
    "rsfeoe",
    &[
        Parameter::new("Input Trim", 0.5)
            .linear(-18.0, 18.0)
            .unit("dB"),
        Parameter::new("Tape Speed", 0.562_341_33)
            .curve(|x| x * x * x * x * 148.5 + 1.5)
            .unit("ips"),
        Parameter::new("Output Trim", 0.5)
            .linear(-18.0, 18.0)
            .unit("dB"),
    ],
);

#[derive(Debug, Default)]
struct State {
    banks: [Bank; 2],
    active: usize,
    before: Direct,
    after: Direct,
    clock: resample::Interpolator,
    noise: noise::Stereo,
}

#[derive(Debug, Default)]
struct Bank {
    bass: [f64; 2],
    fast: [f64; 2],
}

fn flush(sample: f64) -> f64 {
    if sample.abs() < 1.18e-37 { 0.0 } else { sample }
}

impl Bank {
    fn highpass(&mut self, frame: [f64; 2], cutoff: f64) -> [f64; 2] {
        std::array::from_fn(|i| {
            self.bass[i] = flush(self.bass[i]) * (1.0 - cutoff) + frame[i] * cutoff;
            frame[i] - self.bass[i]
        })
    }

    fn record(&mut self, frame: [f64; 2], taper: f64) -> [f64; 2] {
        // Classic2, like the earlier Oxides, never advances the upstream
        // write head. Slots 0 and 131 are written while the slow taps
        // read 4..=130. Only the fast integrator contributes to the sound.
        std::array::from_fn(|i| {
            self.fast[i] = flush(self.fast[i]) / taper + frame[i];
            self.fast[i]
        })
    }
}

fn trim(control: f32) -> f64 {
    10.0_f64.powf((f64::from(control) * 36.0 - 18.0) / 20.0)
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[input, speed, output] = params;
        let scale = math::scale(sample_rate);
        let period = f64::from(self.clock.configure(scale));
        let input = trim(input);
        let output = trim(output);
        let ips = tape::inches_per_second(speed);
        let cutoff = ips / 430.0 / scale;
        let taper = ips / 15.0 / scale * period + 1.0;
        let frequency = 24000.0 / sample_rate;
        let filtered = frequency < 0.49999;
        let before = Coefficients::tune::<Lowpass>(frequency, 1.618033988749895);
        let after = Coefficients::tune::<Lowpass>(frequency, 0.6180339887498949);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let bank = &mut self.banks[self.active];
            let mut frame = bank.highpass(dry, cutoff);
            if filtered {
                frame = self.before.filter::<false>(frame, before);
            }
            if self.clock.advance() {
                let driven = frame.map(|x| Oxide::saturate(x * input));
                self.clock.push(bank.record(driven, taper));
            }
            let mut playback = self.clock.frame().map(Oxide::saturate);
            if filtered {
                playback = self.after.filter::<false>(playback, after);
            }
            [*l, *r] = self.noise.output(playback.map(|x| x * output), precision);
            // The host clock selects the bank even when the tape clock skips a frame.
            self.active ^= 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn impulse_has_no_delayed_prime_taps() {
        let mut bank = Bank::default();
        assert_eq!(bank.record([1.0, -1.0], 2.0), [1.0, -1.0]);
        for age in 1..=132 {
            let expected = flush(2.0_f64.powi(1 - age)) * 0.5;
            assert_eq!(bank.record([0.0; 2], 2.0), [expected, -expected]);
        }
    }

    #[test]
    fn even_cycles_feed_only_the_second_integrator() {
        let mut state = State::default();
        state.render(
            Precision::Double,
            96000.0,
            &[0.5; 3],
            &mut [0.5; 8],
            &mut [-0.5; 8],
        );
        assert_eq!(state.banks[0].fast, [0.0; 2]);
        assert_ne!(state.banks[1].fast, [0.0; 2]);
        assert_ne!(state.banks[0].bass, [0.0; 2]);
    }
}
