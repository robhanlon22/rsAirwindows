use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "PrimeFIR",
    "rsprif",
    &[
        Parameter::new("Freq", 1.0),
        Parameter::new("Window", 0.5),
        Parameter::new("Prime", 0.0),
    ],
);
