//! ConsoleMDBuss · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, console::m, math, noise, ramp};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<airwindows_dsp::resample::Serial<State, 1, 96000>, 1>,
    metadata::METADATA
);

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
    master: m::Master,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = math::scale(sample_rate);
        self.master.prepare(params[0], scale);
        for (l, r) in left.iter_mut().zip(right) {
            let ramp = ramp::Ramp::END;
            let input = self.noise.input(*l, *r);
            let output = self.master.process(input, ramp);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
