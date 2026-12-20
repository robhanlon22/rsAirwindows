//! Console8BussOut · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, clip, console::strip::LinearControl, console8, noise, ramp,
};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<
        airwindows_dsp::resample::Calibrated<State, 1, console8::OutputCeiling, 96000>,
        1,
    >,
    metadata::METADATA
);

#[derive(Debug, Default)]
struct State {
    block_tail: usize,
    trim: LinearControl,
    output: console8::Ultrasonic,
    clip_l: clip::ClipOnly2,
    clip_r: clip::ClipOnly2,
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
        self.output.prepare(sample_rate, 0.52110856);
        for (left_sample, right_sample, ramp) in span.frames(left, right) {
            let input = self.noise.input(*left_sample, *right_sample);
            let in_trim = self.trim.at(ramp);
            let [l, r] = self.output.drive(input, in_trim);
            let output = [self.clip_l.process(l), self.clip_r.process(r)];
            [*left_sample, *right_sample] = self.noise.output(output, precision);
        }
    }
}
