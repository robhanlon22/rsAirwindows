//! BitDualPan · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, bit_shift};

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
struct State;

fn pan_gains(volume: f32, pan: f32) -> [f64; 2] {
    bit_shift::pan(bit_shift::volume_steps(volume), pan)
}
impl Kernel<4> for State {
    fn render(
        &mut self,
        _precision: Precision,
        _sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[left_volume, left_pan, right_volume, right_pan] = params;
        let a = pan_gains(left_volume, left_pan);
        let b = pan_gains(right_volume, right_pan);
        for (l, r) in left.iter_mut().zip(right) {
            [*l, *r] = [*l * a[0] + *r * b[0], *l * a[1] + *r * b[1]];
        }
    }
}
