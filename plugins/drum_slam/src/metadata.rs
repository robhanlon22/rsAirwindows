use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "DrumSlam",
    "rsdrsl",
    &[
        Parameter::new("Drive", 0.0).linear(1.0, 4.0),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
