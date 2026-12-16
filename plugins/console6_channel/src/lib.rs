//! Console6Channel · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::console::strip::LinearControl;
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise, ramp};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Console6Channel", "rscono", &[Parameter::new("Input", 1.0)]);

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
