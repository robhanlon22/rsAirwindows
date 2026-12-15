//! DoublePaul · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Precision, dither};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>("DoublePaul", "rsdbpa", &[]);

#[derive(Default)]
struct State(dither::Taps);
impl Kernel<0> for State {
    fn render(
        &mut self,
        _precision: Precision,
        _sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.0.render(left, right, dither::double_paul);
    }
}
