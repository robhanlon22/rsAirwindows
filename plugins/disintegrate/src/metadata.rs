use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Disintegrate",
    "rsdisi",
    &[
        Parameter::new("Top dB", 0.5).linear(60.0, 140.0),
        Parameter::new("BufSize", 0.5),
        Parameter::new("Layers", 0.2),
        Parameter::new("Filter", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
