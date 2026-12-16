use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "StereoFX",
    "rsstfx",
    &[
        Parameter::new("Wide", 0.0),
        Parameter::new("MonoBs", 0.0),
        Parameter::new("CSquish", 0.0),
    ],
);
