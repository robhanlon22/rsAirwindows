use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BiquadHiLo",
    "rsbiqh",
    &[
        Parameter::new("Highpas", 0.0),
        Parameter::new("Lowpass", 0.0),
    ],
);
