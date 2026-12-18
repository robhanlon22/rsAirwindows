use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::mono(
    "PurestConsole4Mono",
    &[
        Parameter::new("Channel/Bus", 0.0).bipolar_percent(),
        Parameter::percent("Smooth", 0.5),
        Parameter::percent("Fader", 1.0),
    ],
);
