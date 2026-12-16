//! HypersonX · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, filters::limits};
use metadata::MODES;

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State(limits::LowpassBank<1>);
impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.0.process(
            precision,
            (25000.0 / rate).min(0.49),
            [limits::SEVEN[MODES.index(params[0])]],
            left,
            right,
        );
    }
}
