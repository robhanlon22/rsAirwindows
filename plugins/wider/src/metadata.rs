use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Wider",
    "rswidr",
    &[
        Parameter::new("Width", 0.5).linear(-1.0, 1.0),
        Parameter::new("Center", 0.5).linear(-1.0, 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
