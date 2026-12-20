//! Hypersonic · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, filters::limits};

airwindows_dsp::plugin!(stereo, airwindows_dsp::resample::Serial<State, 0, 96000>, metadata::METADATA);

#[derive(Default)]
struct State(limits::LowpassBank<7>);
impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.0.process(
            precision,
            (25000.0 / rate).min(0.49),
            limits::SEVEN,
            left,
            right,
        );
    }
}

#[test]
fn impulse_response_decays_across_alternating_sample_rates() {
    airwindows_validation::checks::assert_rate_decay::<State, _>(
        &[],
        [(44_100, 4), (192_000, 1)],
        1e-06,
    );
}
