//! ClipOnly2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, clip::TimedClipOnly2};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    left: TimedClipOnly2,
    right: TimedClipOnly2,
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.left.prepare(sample_rate);
        self.right.prepare(sample_rate);
        for (l, r) in left.iter_mut().zip(right) {
            *l = self.left.process_at_precision(*l, precision);
            *r = self.right.process_at_precision(*r, precision);
        }
    }
}
