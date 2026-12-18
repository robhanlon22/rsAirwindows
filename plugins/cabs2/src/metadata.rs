use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Cabs2",
    &[
        Parameter::percent("Lowpass", 1.0),
        Parameter::percent("Highpass", 0.0),
    ],
);
