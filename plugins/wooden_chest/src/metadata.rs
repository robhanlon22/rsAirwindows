use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "WoodenChest",
    &[
        Parameter::new("Pattern", 0.0).menu(airwindows_dsp::reverb::four::PATTERNS),
        Parameter::percent("Resonance", 0.5),
        Parameter::percent("Depth", 0.5),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
