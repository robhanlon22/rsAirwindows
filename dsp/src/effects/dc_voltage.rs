//! DCVoltage · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "DCVoltage",
    "rsdcvo",
    &[Parameter::new("Voltage", 0.5).linear(-1.0, 1.0)],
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
        let &[control_voltage] = params;
        let voltage = f64::from(control_voltage) * 2.0 - 1.0;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            *left_sample += voltage;
            *right_sample += voltage;
        }
    }
}
