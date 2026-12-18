use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BiquadHiLo",
    &[
        Parameter::percent("Highpass", 0.0),
        Parameter::percent("Lowpass", 0.0),
    ],
);
