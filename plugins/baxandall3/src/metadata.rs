use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Baxandall3",
    "rsbaxc",
    &[
        Parameter::new("Input", 0.5),
        Parameter::new("Treble", 0.5),
        Parameter::new("Bass", 0.5),
    ],
);
