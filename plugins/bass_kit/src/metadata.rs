use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BassKit",
    "rsbskt",
    &[
        Parameter::new("Drive", 0.5),
        Parameter::new("Voicing", 0.5),
        Parameter::new("BassOut", 0.5).linear(-1.0, 1.0),
        Parameter::new("SubOut", 0.5).linear(-1.0, 1.0),
    ],
);
