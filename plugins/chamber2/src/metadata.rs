use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Chamber2",
    &[
        Parameter::percent("Delay", 0.34),
        Parameter::percent("Feedback", 0.31),
        Parameter::percent("Thickness", 0.28),
        Parameter::percent("Wet", 0.25),
    ],
);
