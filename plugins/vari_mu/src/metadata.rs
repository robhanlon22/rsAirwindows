use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "VariMu",
    "rsvari",
    &[
        Parameter::new("Intensty", 0.0),
        Parameter::new("Speed", 0.5),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
