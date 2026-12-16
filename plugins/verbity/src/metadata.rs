use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Verbity",
    "rsvbty",
    &[
        Parameter::new("Bigness", 0.25),
        Parameter::new("Longness", 0.0),
        Parameter::new("Darkness", 0.25),
        Parameter::new("Wetness", 0.25),
    ],
);
