use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "MultiBandDistortion",
    "rsmbdt",
    &[
        Parameter::new("Freqcy", 0.5),
        Parameter::new("H Gain", 0.0).linear(0.0, 48.0).unit("dB"),
        Parameter::new("L Gain", 0.0).linear(0.0, 48.0).unit("dB"),
        Parameter::new("H Hard", 0.0),
        Parameter::new("L Hard", 0.0),
        Parameter::new("H Mtrx", 1.0),
        Parameter::new("L Mtrx", 1.0),
        Parameter::new("Stable", 1.0),
        Parameter::new("Output", 0.75)
            .curve(|x| (x - 1.0) * 48.0)
            .unit("dB"),
    ],
);
