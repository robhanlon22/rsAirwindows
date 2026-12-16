use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu =
    Menu::new(&["In/Mic", "Out/Mic", "In/DI", "Out/DI", "DefTime", "DefGain"]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Golem",
    "rsgolm",
    &[
        Parameter::new("Balance", 0.5).linear(-1.0, 1.0),
        Parameter::new("Offset", 0.5).linear(-1.0, 1.0),
        Parameter::new("Phase", 0.0).menu(MODES),
    ],
);
