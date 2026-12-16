use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Drive",
    "rsdriv",
    &[
        Parameter::new("Drive", 0.0).linear(0.0, 100.0).unit("%"),
        Parameter::new("Highpass", 0.0),
        Parameter::new("Out Level", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
