use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Weave",
    "rsweav",
    &[
        Parameter::new("Input", 0.1),
        Parameter::new("Smooth", 0.5),
        Parameter::new("Output", 1.0),
    ],
);
