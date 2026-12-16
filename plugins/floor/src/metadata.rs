use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Floor",
    "rsflor",
    &[
        Parameter::new("Floor", 0.0),
        Parameter::new("Drive", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
