use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Density",
    "rsdens",
    &[
        Parameter::new("Density", 0.2).linear(-1.0, 4.0),
        Parameter::new("Highpass", 0.0),
        Parameter::new("Out Level", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
