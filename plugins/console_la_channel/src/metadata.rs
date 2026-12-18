use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ConsoleLAChannel",
    &[
        Parameter::percent("Treble", 0.5),
        Parameter::percent("Mid", 0.5),
        Parameter::percent("Bass", 0.5),
        Parameter::new("Pan", 0.5).bipolar_percent(),
        Parameter::percent("Fader", 0.5),
    ],
);
