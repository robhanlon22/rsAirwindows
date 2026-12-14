//! Luxor · Airwindows (MIT)
use crate::convolution::{
    consoles,
    preamp::{Model, Preamp},
    Tap,
};
use crate::{Descriptor, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Preamp<Luxor>, _>(
    "Luxor",
    "rsluxo",
    &[
        Parameter::new("Hardns", 0.7),
        Parameter::new("Persnlty", 0.3333333).linear(0.0, 3.0),
        Parameter::new("Drive", 0.3333333).linear(0.0, 3.0),
        Parameter::new("Output", 1.0),
    ],
);

#[derive(Default)]
struct Luxor;

impl Model for Luxor {
    const RESPONSE: &'static [Tap] = consoles::TUBE;
    const SMEAR: f64 = 0.031;

    fn compensate(gain: f64, personality: f64) -> f64 {
        gain * (1.0 + 0.1935 * personality)
    }
}
