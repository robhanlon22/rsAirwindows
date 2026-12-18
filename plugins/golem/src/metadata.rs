use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::new(&[
    "Two Mics",
    "Two Mics, Invert Left",
    "Amp and DI",
    "Amp and DI, Invert Left",
    "No Delay",
    "No Delay or Balance",
]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Golem",
    &[
        Parameter::new("Balance", 0.5).linear(-1.0, 1.0),
        Parameter::new("Offset", 0.5).linear(-1.0, 1.0),
        Parameter::new("Mode", 0.0).menu(MODES),
    ],
);
