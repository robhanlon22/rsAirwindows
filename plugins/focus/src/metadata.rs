use airwindows_dsp::{Metadata, Parameter, distortion::MODES};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Focus",
    "rsfocs",
    &[
        Parameter::new("Boost", 0.0).linear(0.0, 12.0).unit("dB"),
        Parameter::new("Focus", 0.5),
        Parameter::new("Mode", 0.5).menu(MODES),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
