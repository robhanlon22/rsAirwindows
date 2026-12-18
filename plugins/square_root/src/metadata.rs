use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "SquareRoot",
    &[
        Parameter::new("Input", 0.5).gain_db(4.0, 2.0),
        Parameter::percent("Soar", 0.0),
        Parameter::new("Output", 0.5).gain_db(4.0, 2.0),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
