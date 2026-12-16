use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::new(&["Normal", "Inverse"]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "PurestWarm",
    "rspuwm",
    &[Parameter::new("Polarity", 0.0).menu(MODES)],
);
