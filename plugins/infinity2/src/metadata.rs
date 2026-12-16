use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Infinity2",
    "rsinfj",
    &[
        Parameter::new("Filter", 1.0),
        Parameter::new("Size", 0.5),
        Parameter::new("Damping", 0.0),
        Parameter::new("Allpass", 1.0),
        Parameter::new("Feedback", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
