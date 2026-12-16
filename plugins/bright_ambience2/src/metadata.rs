use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BrightAmbience2",
    "rsbrac",
    &[
        Parameter::new("Start", 0.2),
        Parameter::new("Length", 0.2),
        Parameter::new("Feedbck", 0.0),
        Parameter::new("Dry/Wet", 0.5),
    ],
);
