//! DitherFloat · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, noise};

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
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        _precision: Precision,
        _sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_offset, control_dither] = params;
        let offset = 2.0_f64.powi((control_offset * 32.0) as i32) - 1.0;
        let blend = f64::from(control_dither);
        for (l, r) in left.iter_mut().zip(right) {
            self.noise.advance();
            *l = round_at_offset(*l, offset, blend, self.noise.left);
            *r = round_at_offset(*r, offset, blend, self.noise.right);
        }
    }
}

fn round_at_offset(input: f64, offset: f64, blend: f64, seed: u32) -> f64 {
    let shifted = input + offset;
    let dither = f64::from(seed) * 3.4e-36 * noise::float_dither_scale(shifted) * blend;
    f64::from((shifted + dither) as f32) - offset
}
