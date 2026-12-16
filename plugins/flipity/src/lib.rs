//! Flipity · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision};
use metadata::MODES;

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

fn route(mode: usize, l: f64, r: f64) -> [f64; 2] {
    let [a, b] = if mode & 4 != 0 { [r, l] } else { [l, r] };
    [
        if mode & 1 != 0 { -a } else { a },
        if mode & 2 != 0 { -b } else { b },
    ]
}
impl Kernel<1> for State {
    fn render(
        &mut self,
        _precision: Precision,
        _sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_flipity] = params;
        let flipity = MODES.index(control_flipity);
        for (l, r) in left.iter_mut().zip(right) {
            [*l, *r] = route(flipity, *l, *r);
        }
    }
}
