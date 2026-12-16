use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "DubPlate2",
    "rsdplu",
    &[
        Parameter::new("Input", 0.5),
        Parameter::new("Treble", 0.5),
        Parameter::new("Bass", 0.5),
    ],
);
