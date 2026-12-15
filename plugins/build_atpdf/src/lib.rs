//! BuildATPDF · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, dither};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BuildATPDF",
    "rsbltp",
    &[
        Parameter::new("First", 0.5).linear(-1.0, 1.0),
        Parameter::new("Second", 0.5).linear(-1.0, 1.0),
        Parameter::new("Third", 0.5).linear(-1.0, 1.0),
        Parameter::new("Fourth", 0.5).linear(-1.0, 1.0),
        Parameter::new("Fifth", 0.5).linear(-1.0, 1.0),
        Parameter::new("Sixth", 0.5).linear(-1.0, 1.0),
        Parameter::new("Seventh", 0.5).linear(-1.0, 1.0),
        Parameter::new("Eighth", 0.5).linear(-1.0, 1.0),
        Parameter::new("Ninth", 0.5).linear(-1.0, 1.0),
        Parameter::new("Tenth", 0.5).linear(-1.0, 1.0),
    ],
);

#[derive(Default)]
struct State(dither::Taps);
impl Kernel<10> for State {
    fn render(
        &mut self,
        _precision: Precision,
        _sample_rate: f64,
        params: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let taps = params.map(|v| f64::from(v * 2.0 - 1.0));
        self.0.render(left, right, |history| {
            history
                .iter()
                .zip(taps)
                .map(|(sample, weight)| sample * weight)
                .sum()
        });
    }
}
