//! BitShiftGain · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, routing};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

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
