use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "DeRez5",
    "rsdrz5",
    &[
        Parameter::new("Derez", 1.0),
        Parameter::new("Trim", 1.0),
        Parameter::new("Square", 0.0),
        Parameter::new("Bright", 1.0),
        Parameter::new("Bassis", 0.0),
        Parameter::new("Output", 1.0),
    ],
);
