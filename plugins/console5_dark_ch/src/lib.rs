//! Console5DarkCh · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, clip, console, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    channels: [console::ServoChannel; 2],
    gain: console::Chase,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let servo = console::Servo::new(rate);
        self.gain.set_at(f64::from(params[0]), rate, 44100.);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let gain = self.gain.advance();
            let driven = input.map(|x| x * gain);
            let output = servo
                .process(&mut self.channels, driven, |x| x.clamp(-1.0, 1.0).sin())
                .map(clip::sine);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
