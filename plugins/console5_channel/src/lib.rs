//! Console5Channel · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, clip, console, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    delta: [console::Difference; 2],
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
        self.gain.set(f64::from(params[0]));
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let gain = self.gain.advance();
            let output = std::array::from_fn(|i| {
                clip::sine(self.delta[i].corrected(
                    input[i] * gain,
                    &servo,
                    console::curve::arcsine,
                ))
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
