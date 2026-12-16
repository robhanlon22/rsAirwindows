//! ClipOnly3 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    clip::{Lookahead, SlewLimits},
    noise,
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

#[derive(Debug, Default)]
struct State {
    left: Lookahead,
    right: Lookahead,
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
        let limits =
            SlewLimits::clip_only3((airwindows_dsp::math::scale(sample_rate) as u32).clamp(1, 16));
        for (l, r) in left.iter_mut().zip(right) {
            *l = self.left.slew_clip(*l, self.noise.left, limits);
            *r = self.right.slew_clip(*r, self.noise.right, limits);
            noise::xorshift(&mut self.noise.left);
            noise::xorshift(&mut self.noise.right);
        }
    }
}
