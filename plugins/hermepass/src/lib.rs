//! Hermepass · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State,2>, metadata::METADATA);

use airwindows_dsp::variable_highpass::{Highpass, Settings};

#[derive(Default)]
struct State {
    channels: [Highpass; 2],
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = Settings::new(rate, *params);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|i| self.channels[i].process(input[i], &settings));
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
