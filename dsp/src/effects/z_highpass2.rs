//! ZHighpass2 · Airwindows (MIT)
use crate::filters::{
    Highpass,
    z::{Filter, Tuning},
};
use crate::{Descriptor, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Filter<Highpass>, _>(
    "ZHighpass2",
    "rszhiq",
    &[
        Parameter::new("Input", 0.1),
        Parameter::new("Freq", 0.5),
        Parameter::new("Output", 1.0),
        Parameter::new("Poles", 0.5),
    ],
);

impl Tuning for Highpass {
    const RESONANCE: f64 = 1.0;

    fn frequency(control: f64, rate: f64) -> f64 {
        f64::powf(control, 4.0) * 9500.0 / rate + 0.00076
    }

    fn clip_factor(_: f64) -> f64 {
        1.0
    }
}
