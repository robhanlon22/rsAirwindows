use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "PDBuss",
    &[
        Parameter::new("Input Gain", 1.0).decibels(),
        Parameter::percent("Drive", 1.0),
    ],
);
