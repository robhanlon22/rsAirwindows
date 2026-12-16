//! MSFlipTimer · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, routing};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State(routing::FlipTimer);
impl Kernel<1> for State {
    fn render(
        &mut self,
        _precision: Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.0
            .render(sample_rate, params[0], left, right, |[l, r]| {
                [(l + r) * 0.5; 2]
            });
    }
}
