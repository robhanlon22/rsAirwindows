use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BrassRider",
    "rsbrsr",
    &[
        Parameter::new("Thresh", 0.0),
        Parameter::new("Dry/Wet", 0.0),
    ],
);
