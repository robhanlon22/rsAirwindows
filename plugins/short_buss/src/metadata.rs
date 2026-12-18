use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ShortBuss",
    &[
        Parameter::new("Feedback", 0.5).linear(-1.0, 1.0),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
