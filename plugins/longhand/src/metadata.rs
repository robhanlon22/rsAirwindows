use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Longhand",
    &[
        Parameter::new("Input", 0.445).gain_db(7.72, 2.0),
        Parameter::new("Output", 1.0).decibels(),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
