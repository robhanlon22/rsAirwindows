use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "PurestSquish",
    &[
        Parameter::percent("Squish", 0.0),
        Parameter::percent("Bass Bloom", 0.0),
        Parameter::new("Output", 1.0).decibels(),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
