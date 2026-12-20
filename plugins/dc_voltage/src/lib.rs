//! DCVoltage · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision};
use metadata::VOLTAGE;

type Offset = airwindows_dsp::ramp::Continuous<State, 1>;
airwindows_dsp::plugin!(stereo, Offset, metadata::METADATA);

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
        let voltage = VOLTAGE.plain(f64::from(params[0]));
        for sample in left.iter_mut().chain(right) {
            *sample += voltage;
        }
    }
}
