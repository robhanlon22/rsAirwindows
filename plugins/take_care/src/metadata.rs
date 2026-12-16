use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "TakeCare",
    "rstcar",
    &[
        Parameter::new("Speed", 0.15),
        Parameter::new("Rando", 0.5),
        Parameter::new("Depth", 0.5),
        Parameter::new("Regen", 0.5),
        Parameter::new("Derez", 0.5),
        Parameter::new("Buffer", 0.5),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
