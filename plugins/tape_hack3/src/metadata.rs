use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "TapeHack3",
    &[
        Parameter::new("Input", 0.1).gain_db(10.0, 1.0),
        Parameter::new("Output", 1.0).gain_db(0.9239, 1.0),
        Parameter::percent("Smooth", 0.5),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
