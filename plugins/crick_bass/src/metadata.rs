use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "CrickBass",
    &[
        Parameter::percent("Drive", 0.5),
        Parameter::percent("Tone", 0.5),
    ],
);
