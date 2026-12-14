//! ZNotch · Airwindows (MIT)
use crate::{Descriptor, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ZNotch",
    "rsznot",
    &[
        Parameter::new("Input", 0.1),
        Parameter::new("Freq", 0.5),
        Parameter::new("Output", 1.0),
        Parameter::new("Poles", 0.5),
    ],
);

use crate::filters::{
    drive::{ZFilter, ZTuning},
    Notch,
};

type State = ZFilter<Notch>;

impl ZTuning for Notch {
    const RESONANCE: f64 = 0.6180339887498949;

    fn cutoff_and_clip(rate: f64, freq: f64) -> (f64, f64) {
        (
            freq.powf(3.0) * 4700.0 / rate + 0.0009963,
            0.91 - (1.0 - freq) * 0.15,
        )
    }
}
