use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::new(&[
    "Unchanged",
    "Invert Left",
    "Invert Right",
    "Invert Both",
    "Swap Channels",
    "Swap then Invert Left",
    "Swap then Invert Right",
    "Swap then Invert Both",
]);

pub(super) const METADATA: Metadata =
    Metadata::stereo("Flipity", &[Parameter::new("Routing", 0.0).menu(MODES)]).with_tail(|_| 0);
