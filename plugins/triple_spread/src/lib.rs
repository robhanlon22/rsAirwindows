//! TripleSpread · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    pitch::{Shifter, Tuning},
};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::resample::Ramped<
    State,
    3,
    airwindows_dsp::resample::Linear<2>,
    airwindows_dsp::reverb::Ceiling<4>,
>;

#[derive(Default)]
struct State(Shifter);
impl Kernel<3> for State {
    fn reset(&mut self) {
        self.0.reset();
    }

    fn render(
        &mut self,
        precision: Precision,
        _: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[spread, tightness, _] = params;
        let speed = (f64::from(spread) * 2.0 - 1.0) * 0.041666666666667;
        let tuning = Tuning {
            speeds: [speed, -speed],
            tightness,
            feedback: 0.0,
        };
        self.0.render(precision, tuning, left, right);
    }
}
