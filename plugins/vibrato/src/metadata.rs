use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Vibrato",
    "rsvibr",
    &[
        Parameter::new("Speed", 0.3),
        Parameter::new("Depth", 0.0),
        Parameter::new("FMSpeed", 0.4),
        Parameter::new("FMDepth", 0.0),
        Parameter::new("Inv/Wet", 1.0).linear(-1.0, 1.0),
    ],
);
