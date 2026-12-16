use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::mono(
    "PurestConsole4Mono",
    "rspc4m",
    &[
        Parameter::new("Cha/Bus", 0.0).unit("mode"),
        Parameter::new("Smooth", 0.5),
        Parameter::new("Fader", 1.0),
    ],
);
