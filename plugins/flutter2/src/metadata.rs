use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Flutter2",
    &[
        Parameter::percent("Flutter", 0.5),
        Parameter::percent("Speed", 0.5),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
