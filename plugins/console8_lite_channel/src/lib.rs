//! Console8LiteChannel · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, clip, console::strip::LinearControl, console8, noise, ramp,
};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<airwindows_dsp::resample::Serial<State, 1, 96000>, 1>,
    metadata::METADATA
);

#[derive(Debug, Default)]
struct State {
    block_tail: usize,
    trim: LinearControl,
    input: console8::Input,
    output: console8::Ultrasonic,
    noise: noise::Stereo,
}

impl Kernel<1> for State {
    fn set_block_tail(&mut self, frames: usize) {
        self.block_tail = frames;
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let span = ramp::Span::take(&mut self.block_tail, left.len());
        let &[control_fader] = params;
        self.trim.set(f64::from(control_fader) * 2.0);
        self.input.prepare(sample_rate, 2.2469796);
        self.output.prepare(sample_rate, 0.80193774);
        for (left_sample, right_sample, ramp) in span.frames(left, right) {
            let input = self.noise.input(*left_sample, *right_sample);
            let in_trim = self.trim.at(ramp);
            let input = self.input.process(input, console8::Response::Channel);
            let output = self.output.drive(input, in_trim).map(clip::sine);
            [*left_sample, *right_sample] = self.noise.output(output, precision);
        }
    }
}
