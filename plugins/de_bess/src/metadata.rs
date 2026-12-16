use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu =
    Menu::with_selector(&["Vox", "Ess"], |x, _| usize::from(x > 0.49999));

pub(super) const METADATA: Metadata = Metadata::stereo(
    "DeBess",
    "rsdebs",
    &[
        Parameter::new("Intense", 0.0),
        Parameter::new("Sharp", 0.5),
        Parameter::new("Depth", 0.5),
        Parameter::new("Filter", 0.5),
        Parameter::new("Sense", 0.0).menu(MODES),
    ],
);
