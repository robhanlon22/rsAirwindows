//! Highpass · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<
        airwindows_dsp::resample::Calibrated<State, 3, airwindows_dsp::resample::Unity, 44100>,
        3,
    >,
    metadata::METADATA
);

use airwindows_dsp::adaptive_cut::{Filter, Settings};

#[derive(Default)]
struct State(Filter);

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[frequency, tightness, wet] = params;
        let frequency = f64::from(frequency);
        let cutoff = frequency.powf(3.0) / math::scale(rate);
        let settings = Settings::new(cutoff, tightness, wet);
        self.0
            .process(precision, settings, left, right, |input, low| input - low);
    }
}
