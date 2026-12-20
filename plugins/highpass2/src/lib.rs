//! Highpass2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, adaptive_cut::Cascade};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<
        airwindows_dsp::resample::Calibrated<State, 4, airwindows_dsp::resample::Unity, 44100>,
        4,
    >,
    metadata::METADATA
);

#[derive(Debug, Default)]
struct State(Cascade);

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.0
            .process(precision, params, left, right, |x, low| x - low);
    }
}
