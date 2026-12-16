use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Distance",
    "rsdist",
    &[
        Parameter::new("Distance", 0.0)
            .linear(0.0, 2.0)
            .unit("miles"),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
