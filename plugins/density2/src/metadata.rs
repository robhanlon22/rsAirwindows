use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Density2",
    "rsden2",
    &[
        Parameter::new("Density", 0.2).linear(-1.0, 4.0),
        Parameter::new("Highpass", 0.0),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
