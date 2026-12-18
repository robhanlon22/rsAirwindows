use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "StereoDoubler",
    &[
        Parameter::new("Detune", 0.6).linear(-1.0, 1.0),
        Parameter::percent("Dry/Wet", 0.6),
    ],
);
