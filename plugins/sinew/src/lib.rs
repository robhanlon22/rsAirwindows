//! Sinew · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<airwindows_dsp::oversampling::Midpoints<State, 1>, 1>,
    metadata::METADATA
);

use airwindows_dsp::slew;

#[derive(Default)]
struct State {
    limits: [slew::Follower; 2],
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
        let threshold = (1.0 - f64::from(params[0])).powf(4.0) / math::scale(rate);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|i| self.limits[i].sinew(input[i], threshold));
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
