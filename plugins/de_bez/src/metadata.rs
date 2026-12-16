use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "DeBez",
    "rsdebz",
    &[
        Parameter::new("DeBez", 0.5),
        Parameter::new("DeRez", 0.5),
        Parameter::new("Inv/Wet", 1.0),
    ],
);
