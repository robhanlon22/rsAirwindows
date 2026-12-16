use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Overheads",
    "rsover",
    &[
        Parameter::new("Compr", 0.0),
        Parameter::new("Sharp", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
