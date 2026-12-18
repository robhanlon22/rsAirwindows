use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::new(&["Positive", "Negative"]);

pub(super) const METADATA: Metadata =
    Metadata::stereo("PurestWarm", &[Parameter::new("Polarity", 0.0).menu(MODES)]);
