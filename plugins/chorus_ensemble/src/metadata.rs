use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ChorusEnsemble",
    "rschen",
    &[
        Parameter::new("Speed", 0.5),
        Parameter::new("Range", 0.5),
        Parameter::new("Dry/Wet", 0.8),
    ],
);
