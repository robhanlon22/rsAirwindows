//! ZRegion · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::filters::{
    drive,
    regions::{Bands, Region},
};
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ZRegion",
    "rszreg",
    &[
        Parameter::new("Input", 0.1),
        Parameter::new("First", 0.5),
        Parameter::new("Last", 0.5),
        Parameter::new("Poles", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Default)]
struct State {
    region: Region,
    output: drive::OutputStage,
    noise: noise::Stereo,
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [input, first, last, poles, wet] = params.map(f64::from);
        let bands = Bands::new(sample_rate, first, last, poles);
        let gain = drive::input_gain(input);
        let output = drive::OutputTuning::new(sample_rate, (15500.0, 0.935), 1.0);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let filtered = self.region.process(dry.map(|x| x * gain), &bands);
            let output = self.output.process(filtered, &output, drive::quintic);
            [*l, *r] = self.noise.output(math::mix(dry, output, wet), precision);
        }
    }
}
