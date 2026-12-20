//! BuildATPDF · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, dither};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State(dither::Taps);
impl Kernel<10> for State {
    fn render(
        &mut self,
        _precision: Precision,
        sample_rate: f64,
        params: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let taps = params.map(|v| f64::from(v * 2.0 - 1.0));
        self.0.render(left, right, sample_rate, |history| {
            history
                .iter()
                .zip(taps)
                .map(|(sample, weight)| sample * weight)
                .sum()
        });
    }
}
