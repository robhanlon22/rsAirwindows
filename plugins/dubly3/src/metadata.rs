use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Dubly3",
    &[
        Parameter::new("Input", 0.5).gain_db(4.0, 2.0),
        Parameter::percent("Tilt", 0.5),
        Parameter::percent("Shape", 0.5),
        Parameter::new("Output", 0.5).gain_db(2.0, 1.0),
    ],
);
