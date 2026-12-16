use airwindows_dsp::{Metadata, Parameter, distortion::MODES};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Distortion",
    "rsdstr",
    &[
        Parameter::new("Input", 0.5)
            .curve(|x| (x - 0.5) * 24.0)
            .unit("dB"),
        Parameter::new("Mode", 0.5).menu(MODES),
        Parameter::new("Output", 0.5)
            .curve(|x| (x - 0.5) * 24.0)
            .unit("dB"),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
