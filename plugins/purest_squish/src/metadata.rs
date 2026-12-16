use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "PurestSquish",
    "rspusq",
    &[
        Parameter::new("Squish", 0.0),
        Parameter::new("BassBlm", 0.0),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
