//! IronOxideClassic2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    filters::{Coefficients, Lowpass, limits::Direct},
    math, noise, ramp,
    tape::{self, Oxide},
};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<Effect,3,0b10>, metadata::METADATA);
type Effect = airwindows_dsp::resample::Serial<State, 3, 44100>;

#[derive(Debug, Default)]
struct State {
    banks: [Bank; 2],
    active: usize,
    before: Direct,
    after: Direct,
    controls: ramp::Gains<2>,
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
    fn highpass(&mut self, frame: [f64; 2], response: &tape::OxideResponse) -> [f64; 2] {
        std::array::from_fn(|i| {
            self.bass[i] = flush(self.bass[i]);
            response.highpass(&mut self.bass[i], frame[i])
        })
    }

    fn record(&mut self, frame: [f64; 2], response: &tape::OxideResponse) -> [f64; 2] {
        // Classic2, like the earlier Oxides, never advances the upstream
        // write head. Slots 0 and 131 are written while the slow taps
        // read 4..=130. Only the fast integrator contributes to the sound.
        std::array::from_fn(|i| {
            self.fast[i] = flush(self.fast[i]);
            response.record(&mut self.fast[i], frame[i])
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
        let input = trim(input);
        let output = trim(output);
        let ips = tape::inches_per_second(speed);
        let frequency = 24000.0 / sample_rate;
        let filtered = frequency < 0.49999;
        let before = Coefficients::tune::<Lowpass>(frequency, std::f64::consts::GOLDEN_RATIO);
        let after = Coefficients::tune::<Lowpass>(frequency, 0.6180339887498949);
        if !filtered {
            self.before = Direct::default();
            self.after = Direct::default();
        }
        let response = tape::OxideResponse::new(ips, ips, scale);
        for (l, r) in left.iter_mut().zip(right) {
            let [input, output] = self.controls.follow([input, output], sample_rate);
            let dry = self.noise.high_gain_input(*l, *r);
            let bank = &mut self.banks[self.active];
            let mut frame = bank.highpass(dry, &response);
            if filtered {
                frame = self.before.filter(frame, before);
            }
            // Both interleaved banks now see every second sample.
            // At an even tape period the other bank never recorded.
            let driven = frame.map(|x| Oxide::saturate(x * input));
            let mut playback = bank.record(driven, &response).map(Oxide::saturate);
            if filtered {
                playback = self.after.filter(playback, after);
            }
            [*l, *r] = self.noise.output(playback.map(|x| x * output), precision);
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
        let response = tape::OxideResponse::new(15., 15., 1.);
        assert_eq!(bank.record([1.0, -1.0], &response), [1.0, -1.0]);
        for age in 1..=132 {
            let expected = flush(2.0_f64.powi(1 - age)) * 0.5;
            assert_eq!(bank.record([0.0; 2], &response), [expected, -expected]);
        }
    }

    #[test]
    fn even_rates_advance_both_integrators() {
        let mut state = State::default();
        state.render(
            Precision::Double,
            96000.0,
            &[0.5; 3],
            &mut [0.5; 8],
            &mut [-0.5; 8],
        );
        assert_ne!(state.banks[0].fast, [0.0; 2]);
        assert_ne!(state.banks[1].fast, [0.0; 2]);
        assert_ne!(state.banks[0].bass, [0.0; 2]);
    }
}
