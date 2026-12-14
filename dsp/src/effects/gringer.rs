//! Gringer · Airwindows (MIT)
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>("Gringer", "rsgrin", &[]);

#[derive(Default)]
struct State {
    noise: crate::noise::Stereo,
    pre: crate::biquad::Stereo,
    post: crate::biquad::Stereo,
}

fn bandpass(filter: &mut crate::biquad::Stereo, [left, right]: [f64; 2]) -> [f64; 2] {
    [filter.left(left), filter.right(right)]
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let frequency = 0.025 / crate::math::scale(rate);
        self.pre.tune_bandpass(frequency, 0.001);
        self.post.tune_bandpass(frequency, 0.001);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let encoded = input.map(f64::sin);
            let rectified = bandpass(&mut self.pre, encoded).map(f64::abs);
            let output = bandpass(&mut self.post, rectified).map(crate::console::curve::arcsine);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
