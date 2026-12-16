use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::new(&["StudioA", "StudioB", "StudioC", "StudioD", "StudioE"]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Cans",
    "rscans",
    &[
        Parameter::new("Room", 0.5).menu(MODES),
        Parameter::new("Diffuse", 0.5),
        Parameter::new("Damping", 0.5),
        Parameter::new("Crossfd", 0.5),
        Parameter::new("Dry/Wet", 0.5),
    ],
);
