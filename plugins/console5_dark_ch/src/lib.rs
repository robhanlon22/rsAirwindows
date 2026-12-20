//! Console5DarkCh · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    clip,
    console::{self, channel},
};

airwindows_dsp::plugin!(stereo, channel::Fader<State>, metadata::METADATA);

#[derive(Default)]
struct State {
    channels: [console::ServoChannel; 2],
}

impl channel::Strip for State {
    const POLARITY: f64 = -1.;
    fn process(&mut self, input: [f64; 2]) -> [f64; 2] {
        let servo = console::Servo::new(44100.);
        servo
            .process(&mut self.channels, input, |x| x.clamp(-1., 1.).sin())
            .map(clip::sine)
    }
}
