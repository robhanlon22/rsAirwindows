use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "PurestConsole4Channel",
    &[
        Parameter::percent("Smooth", 0.5),
        Parameter::new("Pan", 0.5).bipolar_percent(),
        Parameter::percent("Fader", 1.0),
    ],
);
