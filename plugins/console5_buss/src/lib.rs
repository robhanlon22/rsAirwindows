//! Console5Buss · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    clip,
    console::{self, channel},
};

airwindows_dsp::plugin!(stereo, channel::Fader<State>, metadata::METADATA);

#[derive(Default)]
struct State {
    servo: console::Servo,
}

impl channel::Strip for State {
    const POLARITY: f64 = -1.;
    fn process(&mut self, input: [f64; 2]) -> [f64; 2] {
        self.servo
            .process(input.map(console::curve::arcsine), clip::sine)
    }
}
