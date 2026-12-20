//! Mastering · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel,
    mastering::{Settings, Stereo},
};
use metadata::MODES;

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State(Stereo);

impl Kernel<6> for State {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self(Stereo::prepared(c))
    }
    fn reset(&mut self) {
        self.0.reset();
    }

    fn render(
        &mut self,
        precision: airwindows_dsp::Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = Settings::new(sample_rate, *params, MODES, precision);
        self.0
            .process_block(left, right, &settings, |input, _| input);
    }
}
