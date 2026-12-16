use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu =
    Menu::new(&["Chamber", "Spring", "Tiled", "Room", "Stretch", "Zarathu"]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "PocketVerbs",
    "rspkvb",
    &[
        Parameter::new("Type", 0.0).menu(MODES),
        Parameter::new("Size", 0.5),
        Parameter::new("Gating", 0.0),
        Parameter::new("Dry/Wet", 0.5),
    ],
);
