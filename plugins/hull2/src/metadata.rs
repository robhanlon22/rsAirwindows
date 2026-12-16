use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Hull2",
    "rshulm",
    &[
        Parameter::new("Treble", 0.5),
        Parameter::new("Mid", 0.5),
        Parameter::new("Bass", 0.5),
    ],
);
