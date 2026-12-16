use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Acceleration2",
    "rsacem",
    &[
        Parameter::new("Limit", 0.32),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
