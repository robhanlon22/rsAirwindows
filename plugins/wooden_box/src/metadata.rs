use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "WoodenBox",
    &[
        Parameter::new("Pattern", 0.5).menu(airwindows_dsp::reverb::four::PATTERNS),
        Parameter::percent("Resonance", 0.5),
        Parameter::percent("Depth", 0.5),
    ],
);
