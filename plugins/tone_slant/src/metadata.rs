use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ToneSlant",
    "rstosl",
    &[
        Parameter::new("Voicing", 0.0)
            .linear(1.0, 100.0)
            .unit("taps"),
        Parameter::new("Highs", 0.0).linear(-1.0, 1.0),
    ],
);
