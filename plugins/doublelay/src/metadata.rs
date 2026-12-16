use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Doublelay",
    "rsdbla",
    &[
        Parameter::new("Detune", 0.2).linear(-1.0, 1.0),
        Parameter::new("Delay L", 0.1).unit("sec"),
        Parameter::new("Delay R", 0.2).unit("sec"),
        Parameter::new("Feedbk", 0.0),
        Parameter::new("Dry/Wet", 0.6),
    ],
);
