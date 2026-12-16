use airwindows_dsp::{Metadata, Parameter, clock};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "SoftClock",
    "rssftc",
    &[
        Parameter::new("Tempo", 0.2).curve(clock::tempo),
        Parameter::new("Count", 0.2).curve(clock::count),
        Parameter::new("Tuple", 0.2).curve(clock::subdivision),
        Parameter::new("Swing", 0.0),
        Parameter::new("BigBeat", 0.0),
        Parameter::new("Accents", 0.5),
        Parameter::new("Boost", 0.5),
        Parameter::new("Speed", 0.5),
    ],
);
