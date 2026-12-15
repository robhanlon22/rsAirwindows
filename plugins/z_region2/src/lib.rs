//! ZRegion2 · Airwindows (MIT)
#![forbid(unsafe_code)]
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise, ramp};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ZRegion2",
    "rszreh",
    &[
        Parameter::new("Input", 0.1),
        Parameter::new("First", 0.5),
        Parameter::new("Last", 0.5),
        Parameter::new("Poles", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

use airwindows_dsp::filters::{
    drive,
    regions::{Bands, RampedRegion},
    z::Output,
};

#[derive(Debug)]
struct State {
    region: RampedRegion,
    output: Output,
    gain: f64,
    poles: f64,
    mix: f64,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            region: Default::default(),
            output: Default::default(),
            gain: 0.1,
            poles: 0.5,
            mix: 1.0,
            noise: Default::default(),
        }
    }
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [input, first, last, poles, mix] = params.map(f64::from);
        let gain = drive::input_gain(input);
        let bands = Bands::new(rate, first, last, poles);
        self.region.tune(&bands);
        self.output.tune(rate);
        for (l, r, step) in ramp::frames(left, right) {
            let dry = self.noise.input(*l, *r);
            let trim = step.between(self.gain, gain);
            let depth = step.between(self.poles, poles);
            let wet = step.between(self.mix, mix);
            let bands = self
                .region
                .process(dry.map(|x| x * trim), &bands, depth, step);
            let shaped = self.output.process(bands);
            [*l, *r] = self.noise.output(math::mix(dry, shaped, wet), precision);
        }
        self.gain = gain;
        self.mix = mix;
        self.poles = poles;
    }
}
