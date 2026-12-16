use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::new(&["16K", "32K", "44.1K", "48K", "64K", "88.2K", "96K"]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "NonlinearSpace",
    "rsnspc",
    &[
        Parameter::new("SmpRate", 0.3).menu(MODES),
        Parameter::new("Livenes", 0.5),
        Parameter::new("Treble", 0.5),
        Parameter::new("Bass", 0.5),
        Parameter::new("Nonlin", 0.5).linear(-1.0, 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
