use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::mono(
    "Dynamics3Mono",
    &[
        Parameter::percent("Threshold", 1.0),
        Parameter::percent("Attack", 0.382),
        Parameter::percent("Release", 0.618),
        Parameter::new("Expansion/Compression", 1.0)
            .short("Expand/Comp")
            .bipolar_percent(),
    ],
);
