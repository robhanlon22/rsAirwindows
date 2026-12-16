use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "StereoDoubler",
    "rssdub",
    &[
        Parameter::new("Detune", 0.6).linear(-1.0, 1.0),
        Parameter::new("Dry/Wet", 0.6),
    ],
);
