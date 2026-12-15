//! RightoMono · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Precision};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>("RightoMono", "rsrgto", &[]);

#[derive(Debug, Default)]
struct State;

impl Kernel<0> for State {
    fn render(
        &mut self,
        _precision: Precision,
        _sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        left.copy_from_slice(right);
    }
}
