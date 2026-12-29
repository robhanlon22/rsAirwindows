//! BitShiftGain · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State;

impl Kernel<1> for State {
    fn render(
        &mut self,
        _precision: Precision,
        _rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        // The original switch truncates toward zero, including negative steps.
        let steps = (params[0] * 32.0 - 16.0) as i32;
        // Intermediate gains would change the mantissa during automation.
        let gain = 2_f64.powi(steps);
        for (l, r) in left.iter_mut().zip(right) {
            *l *= gain;
            *r *= gain;
        }
    }
}
