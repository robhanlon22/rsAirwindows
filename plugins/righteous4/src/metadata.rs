use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::new(&["16", "24", "32"]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Righteous4",
    "rsrigk",
    &[
        Parameter::new("LTarget", 0.0)
            .linear(-28.0, -4.0)
            .unit("dB"),
        Parameter::new("BtDepth", 0.0).menu(MODES).unit("bit"),
    ],
);
