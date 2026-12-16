use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ButterComp2",
    "rsbtcq",
    &[
        Parameter::new("Compress", 0.0),
        Parameter::new("Output", 0.5).linear(0.0, 2.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
