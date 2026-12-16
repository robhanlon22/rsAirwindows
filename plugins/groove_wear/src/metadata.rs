use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "GrooveWear",
    "rsgrvw",
    &[
        Parameter::new("Wear", 0.064),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
