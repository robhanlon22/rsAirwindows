//! ResEQ2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, delay::FirHistory, math, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug)]
struct State {
    history: FirHistory,
    taps: [f64; 64],
    frequency: f64,
    count: usize,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            history: Default::default(),
            taps: [0.; 64],
            frequency: 0.,
            count: 0,
            noise: noise::Stereo::default(),
        }
    }
}

impl State {
    fn tune(&mut self, frequency: f64, amount: f64) {
        let count = (amount * 63.0 + 1.0) as usize;
        if frequency != self.frequency || count != self.count {
            for (i, weight) in self.taps[..count].iter_mut().enumerate() {
                let phase = i as f64 * frequency;
                let wave = if phase < std::f64::consts::FRAC_PI_4 {
                    (phase * 4.0).sin()
                } else {
                    phase.cos()
                };
                let window =
                    ((count - i) as f64 / count as f64 * std::f64::consts::FRAC_PI_2).sin();
                *weight = wave * frequency * window;
            }
            self.frequency = frequency;
            self.count = count;
        }
    }

    fn convolve(&mut self, input: [f64; 2]) -> [f64; 2] {
        self.history.process(input, &self.taps[1..self.count])
    }
}

impl Kernel<2> for State {
    fn reset(&mut self) {
        self.history.reset();
        self.count = 0;
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [sweep, boost] = params.map(f64::from);
        self.history.prepare(math::scale(sample_rate));
        let frequency = (sweep + 0.15).powf(3.0);
        let amount = boost.powf(2.0);
        self.tune(frequency, amount);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let peak = self.convolve(input);
            let frame =
                std::array::from_fn(|ch| peak[ch] * amount + input[ch] * (1.5 - amount).min(1.));
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_integer_spacing_reaches_the_last_tap_across_wrap() {
        for stride in 1..=4 {
            let mut state = State::default();
            state.history.prepare(stride as f64);
            state.tune(0.5, 1.);
            assert_eq!(state.count, 64);
            assert_eq!(state.taps[0], 0.);
            for _ in 0..511 {
                state.convolve([0.; 2]);
            }
            let input = [1., -0.25];
            assert_eq!(state.convolve(input), [0.; 2]);
            for age in 1..=63 * stride {
                let tap = if age % stride == 0 {
                    state.taps[age / stride]
                } else {
                    0.
                };
                assert_eq!(state.convolve([0.; 2]), input.map(|x| x * tap));
            }
            assert_eq!(state.convolve([0.; 2]), [0.; 2]);
        }
    }
}
