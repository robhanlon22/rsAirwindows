use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::new(&["Neve", "API", "SSL"]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Channel5",
    "rscha5",
    &[
        Parameter::new("Console Type", 0.0).menu(MODES),
        Parameter::new("Drive", 0.0)
            .curve(|x| (x * 100.0).trunc())
            .unit("%"),
        Parameter::new("Output", 1.0),
    ],
);
