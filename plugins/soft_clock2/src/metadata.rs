use airwindows_dsp::{Metadata, Parameter, clock};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "SoftClock2",
    &[
        Parameter::new("Tempo", 0.2).curve(clock::tempo).unit("BPM"),
        Parameter::new("Pattern", 0.2).menu(clock::COUNTS),
        Parameter::new("Subdivision", 0.2)
            .curve(clock::pulses_per_beat)
            .unit("pulses/beat"),
        Parameter::percent("Swing", 0.0),
        Parameter::percent("Peak", 0.0),
        Parameter::percent("Valley", 0.0),
        Parameter::percent("Accents", 0.5),
        Parameter::percent("Boost", 0.5),
        Parameter::percent("Speed", 0.5),
    ],
);
