//! HermeTrim · Airwindows (MIT)
use crate::{Descriptor, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<crate::routing::Trim<3>, _>(
    "HermeTrim",
    "rshmtr",
    &[
        Parameter::new("Left", 0.5).linear(-1.5, 1.5).unit("dB"),
        Parameter::new("Right", 0.5).linear(-1.5, 1.5).unit("dB"),
        Parameter::new("Mid", 0.5).linear(-1.5, 1.5).unit("dB"),
        Parameter::new("Side", 0.5).linear(-1.5, 1.5).unit("dB"),
        Parameter::new("Master", 0.5).linear(-1.5, 1.5).unit("dB"),
    ],
);
