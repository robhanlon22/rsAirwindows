//! Sidepass · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, routing};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<State, 1>,
    metadata::METADATA
);

#[derive(Default)]
struct State(routing::SideFilter);
impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.0.render(
            precision,
            sample_rate,
            params[0],
            left,
            right,
            |side, low| side - low,
        );
    }
}
