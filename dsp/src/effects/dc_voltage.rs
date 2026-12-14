//! DCVoltage · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

const VOLTAGE: Parameter = Parameter::new("Voltage", 0.5).linear(-1.0, 1.0);

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("DCVoltage", "rsdcvo", &[VOLTAGE]);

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
        let voltage = VOLTAGE.plain(f64::from(params[0]));
        for sample in left.iter_mut().chain(right) {
            *sample += voltage;
        }
    }
}
