use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::mono(
    "Pressure6Mono",
    "rsprm6",
    &[Parameter::new("Compres", 0.0), Parameter::new("Ratio", 1.0)],
);
