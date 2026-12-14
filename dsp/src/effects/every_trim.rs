//! EveryTrim · Airwindows (MIT)
use crate::{Descriptor, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<crate::routing::Trim<24>, _>(
    "EveryTrim",
    "rsevtr",
    &[
        Parameter::new("Left", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Right", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Mid", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Side", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Master", 0.5).linear(-12.0, 12.0).unit("dB"),
    ],
);
