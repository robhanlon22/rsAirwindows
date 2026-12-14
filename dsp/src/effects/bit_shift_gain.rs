//! BitShiftGain · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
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
        _precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        // The original switch truncates toward zero, including negative steps.
        let steps = (params[0] * 32.0 - 16.0) as i32;
        let gain = 2.0_f64.powi(steps);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            *left_sample *= gain;
            *right_sample *= gain;
        }
    }
}
