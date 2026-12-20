//! HypersonX · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, filters::limits};
use metadata::MODES;

airwindows_dsp::plugin!(stereo, airwindows_dsp::resample::Serial<State, 1, 96000>, metadata::METADATA);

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

#[test]
fn impulse_response_decays_across_alternating_sample_rates() {
    airwindows_validation::checks::assert_rate_decay::<State, _>(
        &[0.],
        [(44_100, 4), (192_000, 1)],
        1e-06,
    );
}
