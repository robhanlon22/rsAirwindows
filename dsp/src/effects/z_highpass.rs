//! ZHighpass · Airwindows (MIT)
use crate::{Descriptor, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ZHighpass",
    "rszhip",
    &[
        Parameter::new("Input", 0.1),
        Parameter::new("Freq", 0.5),
        Parameter::new("Output", 1.0),
        Parameter::new("Poles", 0.5),
    ],
);

use crate::filters::{
    drive::{ZFilter, ZTuning},
    Highpass,
};

type State = ZFilter<Highpass>;

impl ZTuning for Highpass {
    const RESONANCE: f64 = 1.0;
    const OUTPUT_FILTER: (f64, f64) = (15160.0, 0.7071);
    fn saturate(x: f64) -> f64 {
        x - x * x * x * x.abs() * 0.1768
    }
    fn cutoff_and_clip(rate: f64, freq: f64) -> (f64, f64) {
        (freq.powf(4.0) * 9500.0 / rate + 0.00076, 1.0)
    }
}
