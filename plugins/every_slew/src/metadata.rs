use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "EverySlew",
    "rsevsl",
    &[
        Parameter::new("Slew", 0.0),
        Parameter::new("Depth", 1.0),
        Parameter::new("Halo", 0.16),
        Parameter::new("Inv/Wet", 1.0),
    ],
);
