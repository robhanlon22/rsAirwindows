use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::new(&["Bypass", "UpFront", "SitBack", "Hallway"]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "CansAW",
    "rscant",
    &[Parameter::new("seatPos", 0.2).menu(MODES)],
);
