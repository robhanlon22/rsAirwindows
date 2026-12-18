use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::new(&[
    "Bypass",
    "Mono",
    "Mono Right",
    "Mono Left",
    "Stereo Side",
    "Mono Side",
    "Side Right",
    "Side Left",
]);

pub(super) const METADATA: Metadata =
    Metadata::stereo("MoNoam", &[Parameter::new("Monitor", 0.0).menu(MODES)]);
