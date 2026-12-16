use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Dubly3",
    "rsdblx",
    &[
        Parameter::new("Input", 0.5),
        Parameter::new("Tilt", 0.5),
        Parameter::new("Shape", 0.5),
        Parameter::new("Output", 0.5),
    ],
);
