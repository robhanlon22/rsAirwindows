use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Pafnuty",
    "rsnuty",
    &[
        Parameter::new("Second", 0.5).linear(-1.0, 1.0),
        Parameter::new("Third", 0.5).linear(-1.0, 1.0),
        Parameter::new("Fourth", 0.5).linear(-1.0, 1.0),
        Parameter::new("Fifth", 0.5).linear(-1.0, 1.0),
        Parameter::new("Sixth", 0.5).linear(-1.0, 1.0),
        Parameter::new("Seventh", 0.5).linear(-1.0, 1.0),
        Parameter::new("Eighth", 0.5).linear(-1.0, 1.0),
        Parameter::new("Ninth", 0.5).linear(-1.0, 1.0),
        Parameter::new("Tenth", 0.5).linear(-1.0, 1.0),
        Parameter::new("Elevnth", 0.5).linear(-1.0, 1.0),
        Parameter::new("Twelvth", 0.5).linear(-1.0, 1.0),
        Parameter::new("Thirtnh", 0.5).linear(-1.0, 1.0),
        Parameter::new("Inv/Wet", 1.0).linear(-1.0, 1.0),
    ],
);
