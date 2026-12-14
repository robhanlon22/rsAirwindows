//! Crystal · Airwindows (MIT)
use crate::convolution::{
    consoles,
    preamp::{Model, Preamp},
    Tap,
};
use crate::{Descriptor, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Preamp<Crystal>, _>(
    "Crystal",
    "rscrys",
    &[
        Parameter::new("Hardnss", 0.7),
        Parameter::new("Personl", 1.0),
        Parameter::new("Drive", 0.333).linear(0.0, 3.0),
        Parameter::new("Output", 1.0),
    ],
);

#[derive(Default)]
struct Crystal;

impl Model for Crystal {
    const RESPONSE: &'static [Tap] = consoles::CRYSTAL;
    const SMEAR: f64 = 0.022;
    const FEEDBACK: bool = false;

    fn personality(control: f64) -> f64 {
        control
    }

    fn compensate(gain: f64, personality: f64) -> f64 {
        gain * (1.0 - 0.1695 * personality)
    }
}
