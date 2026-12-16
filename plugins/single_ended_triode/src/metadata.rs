use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "SingleEndedTriode",
    "rssetr",
    &[
        Parameter::new("Triode", 0.0),
        Parameter::new("Clas AB", 0.0),
        Parameter::new("Clas B", 0.0),
        Parameter::new("Dry/Wet", 0.0),
    ],
);
