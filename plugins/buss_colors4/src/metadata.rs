use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::new(&[
    "Dark", "Rock", "Lush", "Vibe", "Holo", "Punch", "Steel", "Tube",
]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BussColors4",
    "rsbsc4",
    &[
        Parameter::new("Color", 0.0).menu(MODES),
        Parameter::new("Input Trim", 0.5)
            .linear(-18.0, 18.0)
            .unit("dB"),
        Parameter::new("Output Trim", 0.5)
            .linear(-18.0, 18.0)
            .unit("dB"),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
