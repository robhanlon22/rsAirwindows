//! Isolator2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, filters::sections::IsolatorBank, math, noise, ramp};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::filters::regions::IsolatorControls<State,4>,
    metadata::METADATA
);

#[derive(Debug, Default)]
struct State {
    lowpass: IsolatorBank,
    noise: noise::Stereo,
}

impl airwindows_dsp::resample::Direct<4> for State {
    fn direct(input: [f64; 2], params: &[f32; 4]) -> [f64; 2] {
        let gain = if *params == [1., 0., 0., 1.] {
            1.
        } else {
            f64::from(params[2]) * (1. - f64::from(params[1]).powi(2))
        };
        input.map(|x| x * gain)
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [frequency, resonance, high, low] = params.map(f64::from);
        let cutoff = (frequency.powf(2.0 * math::scale(sample_rate).sqrt()) * 0.4999).max(0.0005);
        let resonance = resonance.powf(2.0);
        self.lowpass.tune(cutoff, 1.0 + resonance);
        let next_high = high * (1.0 - resonance);
        let next_low = low * (1.0 - resonance);
        let bypass = frequency == 1.0 && next_high <= 0.0 && next_low >= 1.0;

        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            // The crossover keeps tracking the input even at full bypass.
            let filtered = self.lowpass.filter(dry, ramp::Ramp::END);
            self.lowpass.bound::<256>();
            let output = if bypass {
                dry
            } else {
                std::array::from_fn(|i| filtered[i] * next_low + (dry[i] - filtered[i]) * next_high)
            };
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Kernel, Precision, State};

    #[test]
    fn bypass_outputs_dry_audio_but_keeps_the_crossover_running() {
        let render = |impulse| {
            let mut state = State::default();
            let mut left = [impulse];
            let mut right = [0.125];
            state.render(
                Precision::Double,
                44100.0,
                &[1.0, 0.0, 0.0, 1.0],
                &mut left,
                &mut right,
            );
            assert_eq!(left, [impulse]);
            left[0] = 0.25;
            state.render(
                Precision::Double,
                44100.0,
                &[0.5, 0.0, 0.0, 1.0],
                &mut left,
                &mut right,
            );
            [left[0], right[0]]
        };
        let positive = render(0.5);
        let negative = render(-0.5);
        assert_ne!(positive[0], negative[0]);
        assert_eq!(positive[1], negative[1]);
    }
}
