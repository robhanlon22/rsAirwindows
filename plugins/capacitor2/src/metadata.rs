use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Capacitor2",
    "rscapb",
    &[
        Parameter::new("Lowpass", 1.0),
        Parameter::new("Highpass", 0.0),
        Parameter::new("NonLin", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
