//! LRConvolve · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
}

fn signed_mean([l, r]: [f64; 2]) -> f64 {
    let value = (l.abs() * r.abs()).sqrt();
    if (l < 0.0) == (r < 0.0) {
        value
    } else {
        -value
    }
}
impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        for (l, r) in left.iter_mut().zip(right) {
            let input = [*l, *r].map(noise::flush_tiny);
            let output = signed_mean(input);
            [*l, *r] = self.noise.output([output; 2], precision);
        }
    }
}
