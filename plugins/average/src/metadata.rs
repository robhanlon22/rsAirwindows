use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Average",
    "rsaver",
    &[
        Parameter::new("Average", 0.0)
            .linear(1.0, 10.0)
            .unit("taps"),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
