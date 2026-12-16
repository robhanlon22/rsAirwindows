use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::mono(
    "Pressure4Mono",
    "rsprsm",
    &[
        Parameter::new("Pressure", 0.0),
        Parameter::new("Speed", 0.2),
        Parameter::new("Mewiness", 1.0).linear(-1.0, 1.0),
        Parameter::new("Output Gain", 1.0),
    ],
);
