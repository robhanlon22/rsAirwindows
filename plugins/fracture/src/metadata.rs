use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Fracture",
    &[
        Parameter::new("Drive", 0.25).linear(0.0, 4.0),
        Parameter::new("Fracture", 0.5)
            .curve(|x| x * 2.999 + 1.0)
            .unit("π"),
        Parameter::new("Output Level", 1.0).decibels(),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
