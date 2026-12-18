use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ChromeOxide",
    &[
        Parameter::percent("Intensity", 0.5),
        Parameter::percent("Bias", 0.5),
    ],
);
