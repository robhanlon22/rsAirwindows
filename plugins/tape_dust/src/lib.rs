//! TapeDust · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
    random: noise::Random,
    positive: bool,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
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
            // The original shift loop never runs, so only the current
            // sample contributes. TapeDustFix adds the missing history.
            let processed = dry.map(|sample| {
                let random = f64::from(self.random.next_int()) / 2_147_483_647.0;
                let depth = random * range + offset;
                let grain = random * ((1.0 - sample.abs()) * fuzz);
                let signed = if self.positive { grain } else { -grain };
                signed + sample * (1.0 / depth)
            });
            self.positive = !self.positive;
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
