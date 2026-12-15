//! ConsoleXChannel · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Precision, console::x, ramp};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("ConsoleXChannel", "rscnxc", &x::PARAMETERS);

#[derive(Debug, Default)]
struct State(x::Strip);

fn encode(sample: f64) -> f64 {
    let x = sample * 0.618033988749895;
    if x.abs() > 1.0 {
        x.signum()
    } else if x > 0.0 {
        -((-x).ln_1p() * 1.618033988749895).exp_m1()
    } else if x < 0.0 {
        (x.ln_1p() * 1.618033988749895).exp_m1()
    } else {
        x
    }
}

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
            [*l, *r] = self.0.output(frame.map(encode), precision);
        }
    }
}
