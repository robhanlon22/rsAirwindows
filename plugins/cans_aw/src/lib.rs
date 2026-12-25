//! CansAW · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, reverb};
use metadata::MODES;

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::resample::Ramped<State, 1, State, airwindows_dsp::reverb::Ceiling<1>>;

#[derive(Default)]
struct State(reverb::four::Headphones);

impl Kernel<1> for State {
    fn reset(&mut self) {
        self.0.reset();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [diffuse, damping, crossfeed, _] = SEATS[MODES.index(params[0])];
        let seat = [diffuse, damping, crossfeed];
        self.0.render(precision, rate, 3, seat, left, right);
    }
}

// Diffusion stays fixed. Each seating position sets damping, crossfeed and mix.
const SEATS: [[f64; 4]; 4] = [
    [0.89402, 0.538307, 0.183726, 0.0],
    [0.89402, 0.538307, 0.183726, 0.31938],
    [0.89402, 0.640114, 0.366477, 0.395308],
    [0.89402, 0.308438, 0.318292, 0.853204],
];

impl airwindows_dsp::resample::Balance<1> for State {
    fn gains(p: &[f32; 1]) -> [f64; 2] {
        let wet = SEATS[MODES.index(p[0])][3].powf(std::f64::consts::GOLDEN_RATIO);
        [wet, 1. - wet]
    }
}
