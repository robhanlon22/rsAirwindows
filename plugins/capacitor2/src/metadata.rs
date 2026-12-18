use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Capacitor2",
    &[
        Parameter::percent("Lowpass", 1.0),
        Parameter::percent("Highpass", 0.0),
        Parameter::percent("Nonlinearity", 0.0),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
