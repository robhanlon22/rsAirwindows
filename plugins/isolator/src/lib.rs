//! Isolator · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, filters, math};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 3, 0b110>, metadata::METADATA);

#[derive(Default)]
struct State(filters::regions::Isolator);

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [cutoff, high, low] = params.map(f64::from);
        let bypass = cutoff == 1.0 && high == 0.0 && low == 1.0;
        let scale = math::scale(sample_rate);
        let frequency = (cutoff.powf(2.0 * scale.sqrt()) * 0.4999).max(0.001);
        let gains = (!bypass).then_some([high, low]);
        self.0.render(precision, frequency, gains, left, right);
    }
}
