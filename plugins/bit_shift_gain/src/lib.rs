//! BitShiftGain · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, routing};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BitShiftGain",
    "rsbtsh",
    &[Parameter::new("BitShift", 0.5)
        .curve(|x| (x * 32.0 - 16.0).trunc())
        .unit("bits")],
);

#[derive(Debug, Default)]
struct State;

impl Kernel<1> for State {
    fn render(
        &mut self,
        _precision: Precision,
        _sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        // The original switch truncates toward zero, including negative steps.
        let steps = (params[0] * 32.0 - 16.0) as i32;
        let gain = 2.0_f64.powi(steps);
        routing::apply_gains(left, right, [gain; 2]);
    }
}
