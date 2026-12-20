//! TripleSpread · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    pitch::{Shifter, Tuning},
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State(Shifter);
impl Kernel<3> for State {
    fn reset(&mut self) {
        self.0.reset();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[spread, tightness, mix] = params;
        let speed = (f64::from(spread) * 2.0 - 1.0) * 0.041666666666667;
        let tuning = Tuning {
            speeds: [speed, -speed],
            tightness,
            feedback: 0.0,
            wet: f64::from(mix),
        };
        self.0.render(precision, sample_rate, tuning, left, right);
    }
}
