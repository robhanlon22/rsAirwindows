use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ToTape6",
    "rstotu",
    &[
        Parameter::new("Input", 0.5)
            .curve(|x| (x - 0.5) * 24.0)
            .unit("dB"),
        Parameter::new("Soften", 0.5),
        Parameter::new("Head B", 0.5),
        Parameter::new("Flutter", 0.5),
        Parameter::new("Output", 0.5)
            .curve(|x| (x - 0.5) * 24.0)
            .unit("dB"),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
