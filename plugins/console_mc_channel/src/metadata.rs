use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ConsoleMCChannel",
    "rscmcc",
    &[
        Parameter::new("Treble", 0.5),
        Parameter::new("MidFreq", 0.25),
        Parameter::new("MidPeak", 0.0),
        Parameter::new("Bass", 0.5),
        Parameter::new("Pan", 0.5),
        Parameter::new("Fader", 0.5),
    ],
);
