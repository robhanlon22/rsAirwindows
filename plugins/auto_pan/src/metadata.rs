use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "AutoPan",
    &[
        Parameter::percent("Rate", 0.1),
        Parameter::new("Phase Offset", 0.5)
            .linear(-180.0, 180.0)
            .unit("°"),
        Parameter::percent("Width", 0.0),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
