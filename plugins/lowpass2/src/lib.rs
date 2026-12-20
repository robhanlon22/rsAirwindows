//! Lowpass2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, adaptive_cut::Cascade};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<
        airwindows_dsp::resample::Calibrated<State, 4, State, 44100>,
        4,
    >,
    metadata::METADATA
);

#[derive(Debug, Default)]
struct State(Cascade);

impl airwindows_dsp::resample::Direct<4> for State {
    fn direct(input: [f64; 2], params: &[f32; 4]) -> [f64; 2] {
        let gain = 1. - f64::from(params[3]) * (4. * f64::from(params[2])).min(1.);
        input.map(|x| x * gain)
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.0.process(precision, params, left, right, |_, low| low);
    }
}
