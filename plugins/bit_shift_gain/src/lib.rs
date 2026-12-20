//! BitShiftGain · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, bit_shift};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State(bit_shift::Shift);

impl Kernel<1> for State {
    fn render(
        &mut self,
        _precision: Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        // The original switch truncates toward zero, including negative steps.
        let steps = (params[0] * 32.0 - 16.0) as i32;
        for (l, r) in left.iter_mut().zip(right) {
            let gain = self.0.follow(steps, rate);
            *l *= gain;
            *r *= gain;
        }
    }
}
