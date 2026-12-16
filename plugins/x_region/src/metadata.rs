use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "XRegion",
    "rsxreg",
    &[
        Parameter::new("Gain", 0.5),
        Parameter::new("First", 0.5),
        Parameter::new("Last", 0.5),
        Parameter::new("Nuke", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
