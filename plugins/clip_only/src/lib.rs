//! ClipOnly · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    clip::{Curve, Lookahead},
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

// ClipOnly uses the full coefficient precision. ClipOnly2 rounds these products.
const THRESHOLD: f64 = 0.9549925859;
const HARDNESS: f64 = 0.7390851332151606;
const CURVE: Curve = Curve {
    threshold: THRESHOLD,
    edge: THRESHOLD * HARDNESS,
    sustain: THRESHOLD * (1.0 - HARDNESS),
    hardness: HARDNESS,
    softness: 1.0 - HARDNESS,
};

#[derive(Debug, Default)]
struct State {
    left: Lookahead,
    right: Lookahead,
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
            *l = self.left.soft_clip(l.clamp(-4.0, 4.0), CURVE, precision);
            *r = self.right.soft_clip(r.clamp(-4.0, 4.0), CURVE, precision);
        }
    }
}
