//! Console8LiteChannel · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, clip, console8, noise, ramp};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Console8LiteChannel",
    "rsc8cl",
    &[Parameter::new("Fader", 0.5)],
);

#[derive(Debug)]
struct State {
    in_trim_a: f64,
    in_trim_b: f64,
    input: console8::Input,
    output: console8::Ultrasonic,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            in_trim_a: 0.5,
            in_trim_b: 0.5,
            input: Default::default(),
            output: Default::default(),
            noise: Default::default(),
        }
    }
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
        let &[control_fader] = params;
        self.in_trim_a = self.in_trim_b;
        self.in_trim_b = f64::from(control_fader) * 2.0;
        self.input.prepare(sample_rate, 2.2469796);
        self.output.prepare(sample_rate, 0.80193774);
        for (left_sample, right_sample, ramp) in ramp::frames(left, right) {
            let input = self.noise.input(*left_sample, *right_sample);
            let in_trim: f64 = ramp.between(self.in_trim_a, self.in_trim_b);
            let input = self.input.process(input, console8::Response::Channel);
            let output = self.output.drive(input, in_trim).map(clip::sine);
            [*left_sample, *right_sample] = self.noise.output(output, precision);
        }
    }
}
