//! FinalClip · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    clip::{Curve, Lookahead, working_sample},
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

const MAX_SLEW: f64 = 0.618033988749894;
const CURVE: Curve = Curve {
    threshold: 1.618033988749894,
    edge: 1.0,
    sustain: MAX_SLEW,
    hardness: MAX_SLEW,
    softness: 0.381966011250105,
};

#[derive(Debug, Default)]
struct State {
    left: Lookahead,
    right: Lookahead,
}

fn limit_and_clip(channel: &mut Lookahead, sample: f64, precision: Precision) -> f64 {
    let mut input = sample.clamp(-4.0, 4.0);
    let previous = channel.previous();
    if input - previous > MAX_SLEW {
        input = working_sample(previous + MAX_SLEW, precision);
    }
    if input - previous < -MAX_SLEW {
        input = working_sample(previous - MAX_SLEW, precision);
    }
    channel.soft_clip(input, CURVE, precision)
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
            *l = limit_and_clip(&mut self.left, *l, precision);
            *r = limit_and_clip(&mut self.right, *r, precision);
        }
    }
}
