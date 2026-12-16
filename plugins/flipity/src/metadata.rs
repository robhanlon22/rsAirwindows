use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::new(&[
    "Dry", "Flip L", "Flip R", "Flip LR", "Swap LR", "Swip L", "Swip R", "Swip LR",
]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Flipity",
    "rsfpty",
    &[Parameter::new("Flipity", 0.0).menu(MODES)],
);
