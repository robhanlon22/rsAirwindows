//! Isolator · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, filters, math};

// Only the original Isolator follows host Nyquist and accepts audio-rate
// gain edits. The shared stages still project feedback when poles move.
airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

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
        let bypass = *params == [1., 0., 1.];
        let [cutoff, high, low] = filters::regions::Isolator::crossover(*params).map(f64::from);
        let scale = math::scale(sample_rate);
        let frequency = (cutoff.powf(2.0 * scale.sqrt()) * 0.4999).max(0.001);
        let gains = (!bypass).then_some([high, low]);
        self.0.render(precision, frequency, gains, left, right);
    }
}
