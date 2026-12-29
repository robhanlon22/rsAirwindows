//! Slew · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise, oversampling::Midpoints, slew};

// A step to maximum captures the previous output as a held voltage.
airwindows_dsp::plugin!(stereo, Midpoints<State, 1>, metadata::METADATA);

#[derive(Default)]
struct State {
    limits: [slew::Follower; 2],
    noise: noise::Stereo,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        _precision: Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let threshold = slew::threshold(params[0], math::scale(rate));
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|i| self.limits[i].advance(input[i], threshold));
            [*l, *r] = frame;
        }
    }
}
