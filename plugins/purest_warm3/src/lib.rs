//! PurestWarm3 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, console::curve::bias, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 1, 1>, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    compensation: [airwindows_dsp::clip::TimedCompensation; 2],
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let asymmetry = (f64::from(params[0]) - 0.5) * 8.0;
        for stage in &mut self.compensation {
            stage.prepare(rate, 44100.);
        }
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = if asymmetry == 0.0 {
                for stage in &mut self.compensation {
                    stage.skip();
                }
                input
            } else {
                std::array::from_fn(|i| {
                    self.compensation[i].apply(input[i], bias(input[i], asymmetry))
                })
            };
            [*l, *r] = self.noise.output_decorrelated(output, precision);
        }
    }
}
