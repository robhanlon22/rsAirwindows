//! Console8LiteBuss · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, clip, console8, noise, ramp};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Console8LiteBuss",
    "rsc8bl",
    &[Parameter::new("Fader", 0.5)],
)
.with_latency(1);

#[derive(Debug)]
struct State {
    in_trim_a: f64,
    in_trim_b: f64,
    input: console8::Input,
    output: console8::Ultrasonic,
    clip_l: clip::ClipOnly2,
    clip_r: clip::ClipOnly2,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            in_trim_a: 0.5,
            in_trim_b: 0.5,
            input: Default::default(),
            output: Default::default(),
            clip_l: Default::default(),
            clip_r: Default::default(),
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
        self.input.prepare(sample_rate, 0.55495813);
        self.output.prepare(sample_rate, 0.5);
        for (left_sample, right_sample, ramp) in ramp::frames(left, right) {
            let input = self.noise.input(*left_sample, *right_sample);
            let in_trim: f64 = ramp.between(self.in_trim_a, self.in_trim_b);
            let input = self.input.process(input, console8::Response::Buss);
            let input = console8::decode(input);
            let [l, r] = self.output.drive(input, in_trim);
            let output = [self.clip_l.process(l), self.clip_r.process(r)];
            [*left_sample, *right_sample] = self.noise.output(output, precision);
        }
    }
}
