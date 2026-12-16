use airwindows_dsp::{Metadata, Parameter, clock};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "SoftClock2",
    "rssfc2",
    &[
        Parameter::new("Tempo", 0.2).curve(clock::tempo).unit("bpm"),
        Parameter::new("Count", 0.2).menu(clock::COUNTS),
        Parameter::new("Tuple", 0.2)
            .curve(clock::subdivision)
            .unit("th note"),
        Parameter::new("Swing", 0.0),
        Parameter::new("Peak", 0.0),
        Parameter::new("Valley", 0.0),
        Parameter::new("Accents", 0.5),
        Parameter::new("Boost", 0.5),
        Parameter::new("Speed", 0.5),
    ],
);
