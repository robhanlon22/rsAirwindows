//! SlewOnly · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    listening::{Slew, slew_only},
    noise,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    slew: Slew,
    noise: noise::Stereo,
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        _precision: Precision,
        sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        for (l, r) in left.iter_mut().zip(right) {
            let [a, b] = self.noise.input(*l, *r);
            let [x, y] = self.slew.previous([a, b], sample_rate);
            *l = slew_only(a, x);
            *r = slew_only(b, y);
        }
    }
}
