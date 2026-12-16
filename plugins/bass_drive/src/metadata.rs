use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BassDrive",
    "rsbsdr",
    &[
        Parameter::new("Presnce", 0.5),
        Parameter::new("High", 0.5),
        Parameter::new("Mid", 0.5),
        Parameter::new("Low", 0.5),
        Parameter::new("Drive", 0.5),
    ],
);
