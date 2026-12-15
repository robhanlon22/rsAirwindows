//! ZNotch2 · Airwindows (MIT)
use crate::filters::{
    Notch,
    z::{Filter, Tuning},
};
use crate::{Descriptor, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Filter<Notch>, _>(
    "ZNotch2",
    "rsznou",
    &[
        Parameter::new("Input", 0.1),
        Parameter::new("Freq", 0.5),
        Parameter::new("Output", 1.0),
        Parameter::new("Poles", 0.5),
    ],
);

impl Tuning for Notch {
    const RESONANCE: f64 = 0.6180339887498949;

    fn frequency(control: f64, rate: f64) -> f64 {
        f64::powf(control, 3.0) * 4700.0 / rate + 0.0009963
    }

    fn clip_factor(control: f64) -> f64 {
        0.91 - (1.0 - control) * 0.15
    }
}
