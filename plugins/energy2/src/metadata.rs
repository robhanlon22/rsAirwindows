use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Energy2",
    "rsenes",
    &[
        Parameter::new("Hiss", 0.5).linear(-1.0, 1.0),
        Parameter::new("Glitter", 0.5).linear(-1.0, 1.0),
        Parameter::new("Rat", 0.5).linear(-1.0, 1.0),
        Parameter::new("Fizz", 0.5).linear(-1.0, 1.0),
        Parameter::new("Scrape", 0.5).linear(-1.0, 1.0),
        Parameter::new("Chug", 0.5).linear(-1.0, 1.0),
        Parameter::new("Yowr", 0.5).linear(-1.0, 1.0),
        Parameter::new("Snarl", 0.5).linear(-1.0, 1.0),
        Parameter::new("I/Dr/Wt", 1.0).linear(-1.0, 1.0),
    ],
);
