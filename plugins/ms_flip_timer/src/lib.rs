//! MSFlipTimer · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, routing};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "MSFlipTimer",
    "rsmsft",
    &[Parameter::new("Minutes", 0.0).linear(1.0, 10.0)],
);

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
