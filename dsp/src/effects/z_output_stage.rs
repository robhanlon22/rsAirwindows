//! ZOutputStage · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ZOutputStage",
    "rszout",
    &[Parameter::new("Input", 0.1), Parameter::new("Output", 1.0)],
);

use crate::filters::drive::{OutputStage, OutputTuning, input_gain, quintic};

#[derive(Default)]
struct State {
    output: OutputStage,
    noise: crate::noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [input, output] = params.map(f64::from);
        let gain = input_gain(input);
        let tuning = OutputTuning::new(rate, (15500.0, 0.935), output);
        for (l, r) in left.iter_mut().zip(right) {
            let signal = self.noise.input(*l, *r).map(|sample| sample * gain);
            let frame = self.output.process(signal, &tuning, quintic);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
