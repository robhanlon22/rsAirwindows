use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Dattorro",
    "rsdatt",
    &[
        Parameter::new("Freq", 0.5),
        Parameter::new("Reso", 0.5),
        Parameter::new("Output", 1.0),
    ],
);
