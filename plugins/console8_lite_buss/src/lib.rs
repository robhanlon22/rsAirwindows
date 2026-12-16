//! Console8LiteBuss · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision, clip, console::strip::LinearControl, console8, noise, ramp,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

#[derive(Debug, Default)]
struct State {
    trim: LinearControl,
    input: console8::Input,
    output: console8::Ultrasonic,
    clip_l: clip::ClipOnly2,
    clip_r: clip::ClipOnly2,
    noise: noise::Stereo,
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
        self.trim.set(f64::from(control_fader) * 2.0);
        self.input.prepare(sample_rate, 0.55495813);
        self.output.prepare(sample_rate, 0.5);
        for (left_sample, right_sample, ramp) in ramp::frames(left, right) {
            let input = self.noise.input(*left_sample, *right_sample);
            let in_trim = self.trim.at(ramp);
            let input = self.input.process(input, console8::Response::Buss);
            let input = console8::decode(input);
            let [l, r] = self.output.drive(input, in_trim);
            let output = [self.clip_l.process(l), self.clip_r.process(r)];
            [*left_sample, *right_sample] = self.noise.output(output, precision);
        }
    }
}
