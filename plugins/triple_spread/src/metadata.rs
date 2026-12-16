use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "TripleSpread",
    "rstrsp",
    &[
        Parameter::new("Spread", 0.5).linear(-1.0, 1.0),
        Parameter::new("Tighten", 0.5),
        Parameter::new("Dry/Wet", 0.5),
    ],
);
