use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BrightAmbience3",
    "rsbrad",
    &[
        Parameter::new("Start", 1.0),
        Parameter::new("Length", 0.0),
        Parameter::new("Feedback", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
