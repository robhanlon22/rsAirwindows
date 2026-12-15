//! ZBandpass · Airwindows (MIT)
use crate::{Descriptor, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ZBandpass",
    "rszbap",
    &[
        Parameter::new("Input", 0.1),
        Parameter::new("Freq", 0.5),
        Parameter::new("Output", 1.0),
        Parameter::new("Poles", 0.5),
    ],
);

use crate::filters::{
    Bandpass,
    drive::{ZFilter, ZTuning},
};

type State = ZFilter<Bandpass>;

impl ZTuning for Bandpass {
    const RESONANCE: f64 = 0.314;
    const SCALE_FIRST: bool = false;
    fn cutoff_and_clip(rate: f64, freq: f64) -> (f64, f64) {
        (
            freq.powf(4.0) * 14300.0 / rate + 0.00079,
            1.0 - (1.0 - freq) * 0.304,
        )
    }
}
