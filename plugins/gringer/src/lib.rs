//! Gringer · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, biquad, console, math, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    pre: biquad::Stereo,
    post: biquad::Stereo,
}

fn bandpass(filter: &mut biquad::Stereo, [left, right]: [f64; 2]) -> [f64; 2] {
    [filter.left(left), filter.right(right)]
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let frequency = 0.025 / math::scale(rate);
        let q = airwindows_dsp::filters::matched_q(1102.5, rate, 0.001);
        self.pre.tune_bandpass(frequency, q);
        self.post.tune_bandpass(frequency, q);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let encoded = input.map(f64::sin);
            let rectified = bandpass(&mut self.pre, encoded).map(f64::abs);
            let output = bandpass(&mut self.post, rectified).map(console::curve::arcsine);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
