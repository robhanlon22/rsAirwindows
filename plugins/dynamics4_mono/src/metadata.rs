use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::mono(
    "Dynamics4Mono",
    &[
        Parameter::percent("Drive", 0.1),
        Parameter::percent("Compression", 0.0),
        Parameter::percent("Attack", 0.382),
        Parameter::percent("Release", 0.618),
    ],
);
