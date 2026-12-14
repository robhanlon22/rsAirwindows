//! Weave · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Weave",
    "rsweav",
    &[
        Parameter::new("Input", 0.1),
        Parameter::new("Smooth", 0.5),
        Parameter::new("Output", 1.0),
    ],
);

use crate::console::purest::{sine_series, timing, Compensation, Fader};

#[derive(Default)]
struct State {
    input: Fader,
    output: Fader,
    compensation: [Compensation; 2],
    noise: crate::noise::Stereo,
}

fn spiral(input: f64) -> f64 {
    if input == 0.0 {
        return input;
    }
    let sample = input.clamp(-1.0, 1.0) * 1.27;
    let weave = sample.abs().sqrt();
    sine_series(sample * weave) / weave
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[input, smooth, output] = params;
        let timing = timing(rate, smooth);
        for (l, r) in left.iter_mut().zip(right) {
            let drive = self.input.gain(&timing, f64::from(input) * 10.0) * 0.5;
            let gain = self.output.gain(&timing, f64::from(output)) * 0.5;
            let signal = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|i| {
                let x = signal[i] * drive;
                self.compensation[i].apply(x, spiral(x)) * gain
            });
            [*l, *r] = self.noise.output_decorrelated(frame, precision);
        }
    }
}
