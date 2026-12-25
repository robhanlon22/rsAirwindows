//! Cans · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, reverb};
use metadata::MODES;

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<Effect,5,0b100>, metadata::METADATA);
type Effect = airwindows_dsp::resample::Ramped<State, 5, State, airwindows_dsp::reverb::Ceiling<1>>;

#[derive(Default)]
struct State(reverb::four::Headphones);

impl Kernel<5> for State {
    fn reset(&mut self) {
        self.0.reset();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[room, diffuse, damping, crossfeed, _] = params;
        let settings = [diffuse, damping, crossfeed].map(f64::from);
        self.0
            .render(precision, rate, MODES.index(room), settings, left, right);
    }
}

impl airwindows_dsp::resample::Balance<5> for State {
    fn gains(p: &[f32; 5]) -> [f64; 2] {
        let wet = f64::from(p[4]).powf(std::f64::consts::GOLDEN_RATIO);
        [wet, 1. - wet]
    }
}
