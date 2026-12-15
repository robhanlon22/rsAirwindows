//! SlewOnly · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Precision, listening::slew_only, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>("SlewOnly", "rsslon", &[]);

#[derive(Debug, Default)]
struct State {
    previous: [f64; 2],
    noise: noise::Stereo,
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        _precision: Precision,
        _sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        for (l, r) in left.iter_mut().zip(right) {
            let [a, b] = self.noise.input(*l, *r);
            *l = slew_only(a, &mut self.previous[0]);
            *r = slew_only(b, &mut self.previous[1]);
        }
    }
}
