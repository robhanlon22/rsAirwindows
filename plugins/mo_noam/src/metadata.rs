use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::new(&[
    "Bypass", "Mono", "MonoR", "MonoL", "Side", "SideM", "SideR", "SideL",
]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "MoNoam",
    "rsmnom",
    &[Parameter::new("Monotor", 0.0).menu(MODES)],
);
