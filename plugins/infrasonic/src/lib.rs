//! Infrasonic · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, filters::limits};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State(limits::Cut<5, true>);
impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.0
            .process(precision, rate, [20.0; 5], limits::FIVE, left, right);
    }
}

#[test]
fn rate_changes_do_not_sustain_a_single_hit() {
    airwindows_validation::checks::assert_rate_decay::<State, _>(
        &[],
        [(44_100, 512), (192_000, 2048)],
        1e-06,
    );
}
