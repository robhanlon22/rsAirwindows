use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "VerbThic",
    "rsvthc",
    &[
        Parameter::new("Replace", 0.5),
        Parameter::new("Derez", 1.0),
        Parameter::new("Filter", 1.0),
        Parameter::new("Wider", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
