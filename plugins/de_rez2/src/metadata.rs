use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "DeRez2",
    "rseerz",
    &[
        Parameter::new("Rate", 1.0),
        Parameter::new("Rez", 1.0),
        Parameter::new("Hard", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
