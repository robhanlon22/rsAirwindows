//! C5RawBuss · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, clip, console, noise};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<console::channel::Raw<State>, 1>,
    metadata::METADATA
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    delta: [console::Difference; 2],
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
        let scale = airwindows_dsp::math::scale(rate);
        let centering = (1.0 - (f64::from(params[0]) * 0.5).powf(5.0)).powf(1. / scale);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = std::array::from_fn(|i| {
                self.delta[i].raw(
                    console::curve::arcsine(input[i]),
                    centering,
                    clip::sine,
                    scale,
                )
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
