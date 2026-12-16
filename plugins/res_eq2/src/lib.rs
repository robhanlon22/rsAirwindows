//! ResEQ2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, delay::History, math, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug)]
struct State {
    // The oldest tap is 63 strides of at most four samples.
    history: History<[f64; 2], 256>,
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

    #[inline]
    fn convolve(&mut self, input: [f64; 2], stride: usize) -> [f64; 2] {
        self.history.push(input);
        let weight = [1., 0.5, 0.333, 0.25][stride - 1];
        let mut peak = [0.; 2];
        // Tap zero has a zero sine coefficient. Each remaining group
        // reads its oldest sample first, moving toward the write head.
        for (i, &tap) in self.taps[..self.count].iter().enumerate().skip(1) {
            for offset in 0..stride {
                let frame = self.history.at(i * stride - offset);
                for ch in 0..2 {
                    peak[ch] += frame[ch] * tap * weight;
                }
            }
        }
        peak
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
        let stride = math::scale(sample_rate).floor().clamp(1.0, 4.0) as usize;
        let frequency = (sweep + 0.15).powf(3.0);
        let amount = boost.powf(2.0);
        self.tune(frequency, amount);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let peak = self.convolve(input, stride);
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
    fn each_stride_reaches_the_last_group_across_wrap() {
        for (i, weight) in [1.0, 0.5, 0.333, 0.25].into_iter().enumerate() {
            let stride = i + 1;
            let mut state = State::default();
            state.tune(0.5, 1.0);
            assert_eq!(state.count, 64);
            assert_eq!(state.taps[0], 0.0);
            for _ in 0..255 {
                state.history.push([0.0; 2]);
            }
            let input = [1.0, -0.25];
            assert_eq!(state.convolve(input, stride), [0.0; 2]);
            for age in 1..=63 * stride {
                let tap = state.taps[age.div_ceil(stride)];
                assert_eq!(
                    state.convolve([0.0; 2], stride),
                    input.map(|x| x * tap * weight)
                );
            }
            assert_eq!(state.convolve([0.0; 2], stride), [0.0; 2]);
        }
    }
}
