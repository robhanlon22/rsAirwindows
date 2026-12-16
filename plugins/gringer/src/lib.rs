//! Gringer · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, biquad, console, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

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
        self.pre.tune_bandpass(frequency, 0.001);
        self.post.tune_bandpass(frequency, 0.001);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let encoded = input.map(f64::sin);
            let rectified = bandpass(&mut self.pre, encoded).map(f64::abs);
            let output = bandpass(&mut self.post, rectified).map(console::curve::arcsine);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
