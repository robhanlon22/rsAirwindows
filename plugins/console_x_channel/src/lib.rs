//! ConsoleXChannel · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    console::{curve, x},
    ramp,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("ConsoleXChannel", "rscnxc", &x::PARAMETERS);

#[derive(Debug, Default)]
struct State(x::Strip);

impl Kernel<37> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 37],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let block = self.0.prepare(sample_rate, params);
        for (l, r, ramp) in ramp::frames(left, right) {
            let frame = self.0.process([*l, *r], ramp, &block);
            [*l, *r] = self.0.output(frame.map(curve::scaled_encode), precision);
        }
    }
}
