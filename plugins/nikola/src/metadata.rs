use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Nikola",
    "rsniko",
    &[
        Parameter::new("Voltage", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
