use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::new(&["Reso A", "Reso B", "Reso C", "Reso D", "Reso E"]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "UltrasonX",
    "rsultx",
    &[Parameter::new("Q", 0.5).menu(MODES)],
);
