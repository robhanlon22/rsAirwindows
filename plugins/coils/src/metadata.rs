use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Coils",
    "rscoil",
    &[
        Parameter::new("Saturat", 0.0),
        Parameter::new("Core DC", 0.5).linear(-1.0, 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
