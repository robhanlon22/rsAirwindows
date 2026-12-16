use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Flutter2",
    "rsfluu",
    &[
        Parameter::new("Flutter", 0.5),
        Parameter::new("Speed", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
