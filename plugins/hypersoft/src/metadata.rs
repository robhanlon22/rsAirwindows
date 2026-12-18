use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Hypersoft",
    &[
        Parameter::percent("Input", 0.5),
        Parameter::percent("Depth", 0.5),
        Parameter::percent("Brightness", 0.5),
        Parameter::percent("Output", 0.5),
    ],
);
