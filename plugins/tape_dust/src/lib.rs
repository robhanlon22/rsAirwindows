//! TapeDust · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State,2>, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
    random: noise::Random,
    positive: bool,
    draws: [airwindows_dsp::resample::Generator; 2],
}

impl Kernel<2> for State {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            noise: Default::default(),
            random: Default::default(),
            positive: Default::default(),
            draws: std::array::from_fn(|_| airwindows_dsp::resample::Generator::prepared(c)),
        }
    }
    fn reset(&mut self) {
        self.noise = Default::default();
        self.random = Default::default();
        self.positive = false;
        for draw in &mut self.draws {
            draw.reset();
        }
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [dust, wet] = params.map(f64::from);
        let range = dust.powf(2.0) * 5.0;
        let offset = range * 0.4 + 1.0;
        let fuzz = range * 0.002;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            // The original shift loop never runs. Its random level and
            // signed grain need a clock, but the input has no delay at all.
            // Generate both coefficients together and interpolate the
            // change from unity to avoid muting a cold transport.
            let processed = std::array::from_fn(|i| {
                let [change, grain] = self.draws[i].render(sample_rate, || {
                    let random = f64::from(self.random.next_int()) / 2_147_483_647.0;
                    let depth = random * range + offset;
                    let signed = if self.positive { random } else { -random };
                    if i == 1 {
                        self.positive = !self.positive;
                    }
                    [1. / depth - 1., signed * fuzz]
                });
                dry[i] * (1. + change) + grain * (1. - dry[i].abs())
            });
            [*l, *r] = self.noise.output(math::mix(dry, processed, wet), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::State;
    use airwindows_dsp::{Kernel, Precision};

    #[test]
    fn changing_the_previous_input_leaves_the_current_sample_alone() {
        let process = |first| {
            let mut left = [first, 0.25];
            let mut right = [-first, -0.125];
            State::default().render(Precision::Double, 44100., &[1., 1.], &mut left, &mut right);
            [left[1], right[1]]
        };
        assert_eq!(process(0.75), process(-0.25));
    }
}
