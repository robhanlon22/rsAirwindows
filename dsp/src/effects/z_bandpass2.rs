//! ZBandpass2 · Airwindows (MIT)
use crate::filters::{
    Bandpass,
    z::{Filter, Tuning},
};
use crate::{Descriptor, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Filter<Bandpass>, _>(
    "ZBandpass2",
    "rszbaq",
    &[
        Parameter::new("Input", 0.1),
        Parameter::new("Freq", 0.5),
        Parameter::new("Output", 1.0),
        Parameter::new("Poles", 0.5),
    ],
);

impl Tuning for Bandpass {
    const RESONANCE: f64 = 0.314;

    fn frequency(control: f64, rate: f64) -> f64 {
        f64::powf(control, 4.0) * 14300.0 / rate + 0.00079
    }

    fn clip_factor(control: f64) -> f64 {
        1.0 - (1.0 - control) * 0.304
    }
}
