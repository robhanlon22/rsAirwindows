//! YHighpass · Airwindows (MIT)
use crate::filters::{Highpass, y::Filter};
use crate::{Descriptor, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Filter<Highpass, true>, _>(
    "YHighpass",
    "rsyhip",
    &[
        Parameter::new("Gain", 0.1),
        Parameter::new("Freq", 0.5),
        Parameter::new("Reson8", 0.1),
        Parameter::new("ResEdge", 0.1),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
