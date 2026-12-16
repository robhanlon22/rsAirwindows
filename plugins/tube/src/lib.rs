//! Tube · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    console::{Average, curve::Tube},
    math, noise,
};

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
    pre: Average,
    post: Average,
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
        let oversampled = math::scale(rate) > 1.9;
        let gain = 1.0 + f64::from(params[0]) * 0.2246161992650486;
        let tube = Tube::new(params[0], 5.0);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let filtered = if oversampled {
                self.pre.push(input)
            } else {
                input
            };
            let driven = filtered.map(|x| (x * gain).clamp(-1.0, 1.0));
            let shaped = driven.map(|x| tube.saturate(x));
            let output = if oversampled {
                self.post.push(shaped)
            } else {
                shaped
            };
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
