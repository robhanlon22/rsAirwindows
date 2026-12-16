use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Air2",
    "rsaiys",
    &[
        Parameter::new("Hiss", 0.5).linear(-1.0, 1.0),
        Parameter::new("Glitter", 0.5).linear(-1.0, 1.0),
        Parameter::new("Air", 0.5).linear(-1.0, 1.0),
        Parameter::new("Silk", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
