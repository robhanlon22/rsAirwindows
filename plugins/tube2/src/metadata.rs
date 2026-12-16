use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Tube2",
    "rstubf",
    &[Parameter::new("Input", 0.5), Parameter::new("Tube", 0.5)],
);
