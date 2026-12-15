//! ZLowpass2 · Airwindows (MIT)
use crate::filters::{
    Lowpass,
    z::{Filter, Tuning},
};
use crate::{Descriptor, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Filter<Lowpass>, _>(
    "ZLowpass2",
    "rszloq",
    &[
        Parameter::new("Input", 0.1),
        Parameter::new("Freq", 0.5),
        Parameter::new("Output", 1.0),
        Parameter::new("Poles", 0.5),
    ],
);

impl Tuning for Lowpass {
    const RESONANCE: f64 = 0.7071;

    fn frequency(control: f64, rate: f64) -> f64 {
        f64::powf(control, 3.0) * 18930.0 / rate + 0.00162
    }

    fn clip_factor(control: f64) -> f64 {
        1.212 - (1.0 - control) * 0.496
    }
}
