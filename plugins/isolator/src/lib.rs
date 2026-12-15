//! Isolator · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, filters, math};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Isolator",
    "rsisol",
    &[
        Parameter::new("Freq", 1.0),
        Parameter::new("High", 0.0),
        Parameter::new("Low", 1.0),
    ],
);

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
