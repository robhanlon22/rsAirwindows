//! Console6Channel · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, console::strip::LinearControl, noise, ramp};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    trim: LinearControl,
    noise: noise::Stereo,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_input] = params;
        self.trim.set(f64::from(control_input));
        for (l, r, ramp) in ramp::frames(left, right) {
            let gain = self.trim.at(ramp);
            let output = self.noise.input(*l, *r).map(|sample| encode(sample * gain));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

fn encode(sample: f64) -> f64 {
    let x = sample.clamp(-1.0, 1.0);
    x * (2.0 - x.abs())
}
