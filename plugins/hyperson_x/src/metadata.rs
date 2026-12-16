use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::new(&[
    "Reso A", "Reso B", "Reso C", "Reso D", "Reso E", "Reso F", "Reso G",
]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "HypersonX",
    "rshypx",
    &[Parameter::new("Q", 0.5).menu(MODES)],
);
