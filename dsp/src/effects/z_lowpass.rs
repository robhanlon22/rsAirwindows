//! ZLowpass · Airwindows (MIT)
use crate::{Descriptor, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ZLowpass",
    "rszlop",
    &[
        Parameter::new("Input", 0.1),
        Parameter::new("Freq", 0.5),
        Parameter::new("Output", 1.0),
        Parameter::new("Poles", 0.5),
    ],
);

use crate::filters::{
    drive::{ZFilter, ZTuning},
    Lowpass,
};

type State = ZFilter<Lowpass>;

impl ZTuning for Lowpass {
    const RESONANCE: f64 = 0.7071;

    fn cutoff_and_clip(rate: f64, freq: f64) -> (f64, f64) {
        (
            freq.powf(3.0) * 18930.0 / rate + 0.00162,
            1.212 - (1.0 - freq) * 0.496,
        )
    }
}
