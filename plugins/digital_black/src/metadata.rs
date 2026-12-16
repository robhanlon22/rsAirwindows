use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "DigitalBlack",
    "rsdgbk",
    &[
        Parameter::new("Thresh", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
