//! LRConvolve · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>("LRConvolve", "rslrcv", &[]);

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
            let input = self.noise.input(*l, *r);
            let output = signed_mean(input);
            [*l, *r] = self.noise.output([output; 2], precision);
        }
    }
}
