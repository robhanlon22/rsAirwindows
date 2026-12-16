use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ZRegion2",
    "rszreh",
    &[
        Parameter::new("Input", 0.1),
        Parameter::new("First", 0.5),
        Parameter::new("Last", 0.5),
        Parameter::new("Poles", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
