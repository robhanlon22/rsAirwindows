use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "DarkNoise",
    &[
        Parameter::percent("Frequency", 0.5),
        Parameter::percent("Dark", 1.0),
        Parameter::new("Output", 1.0).gain_db(0.5, 1.0),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
