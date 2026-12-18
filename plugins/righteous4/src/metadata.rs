use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::new(&["16-bit", "24-bit", "No Quantization"]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Righteous4",
    &[
        Parameter::new("Target Level", 0.0)
            .linear(-28.0, -4.0)
            .unit("dB"),
        Parameter::new("Quantization", 0.0).menu(MODES),
    ],
);
