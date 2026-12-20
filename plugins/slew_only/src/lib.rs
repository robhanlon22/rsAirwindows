//! SlewOnly · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, listening::slew_at_scale, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    previous: [f64; 2],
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
        let scale = airwindows_dsp::math::scale(sample_rate);
        for (l, r) in left.iter_mut().zip(right) {
            let [a, b] = self.noise.input(*l, *r);
            *l = slew_at_scale(a, self.previous[0], scale);
            *r = slew_at_scale(b, self.previous[1], scale);
            self.previous = [a, b];
        }
    }
}
