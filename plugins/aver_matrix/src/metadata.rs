use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "AverMatrix",
    &[
        Parameter::new("Average", 0.0)
            .linear(1.0, 10.0)
            .unit("taps"),
        Parameter::new("Depth", 0.0).linear(1.0, 10.0).unit("poles"),
        Parameter::new("Invert/Dry/Wet", 1.0).bipolar_percent(),
    ],
);
