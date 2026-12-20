//! Balanced · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise};
use metadata::shift;

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    gain: airwindows_dsp::bit_shift::Shift,
    noise: noise::Stereo,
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
        let steps = shift(f64::from(params[0])) as i32 - 1;
        for (l, r) in left.iter_mut().zip(right) {
            let [a, b] = self.noise.high_gain_input(*l, *r);
            let side = (a - b) * self.gain.follow(steps, rate);
            [*l, *r] = self.noise.output([side; 2], precision);
        }
    }
}
