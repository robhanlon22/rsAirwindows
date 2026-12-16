use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::mono(
    "Dynamics2Mono",
    "rsdym2",
    &[
        Parameter::new("Thresh", 1.0),
        Parameter::new("Attack", 0.5),
        Parameter::new("Release", 0.5),
        Parameter::new("Gate", 0.0),
    ],
);
