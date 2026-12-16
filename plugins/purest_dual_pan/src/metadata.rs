use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "PurestDualPan",
    "rspdpn",
    &[
        Parameter::new("L Vol", 0.5),
        Parameter::new("L Pan", 0.0),
        Parameter::new("R Vol", 0.5),
        Parameter::new("R Pan", 1.0),
    ],
);
