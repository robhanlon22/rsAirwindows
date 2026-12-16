//! ClipOnly2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, clip::ClipOnly2};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    left: ClipOnly2,
    right: ClipOnly2,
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
            *l = self.left.process_at_precision(*l, precision);
            *r = self.right.process_at_precision(*r, precision);
        }
    }
}
