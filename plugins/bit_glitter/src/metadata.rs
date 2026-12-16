use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BitGlitter",
    "rsbtgt",
    &[
        Parameter::new("Input", 0.5).linear(-18.0, 18.0),
        Parameter::new("Glitter", 0.0),
        Parameter::new("Output", 0.5).linear(-18.0, 18.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
