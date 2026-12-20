use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ResEQ",
    &[
        Parameter::percent("Resonance 1", 0.0),
        Parameter::percent("Resonance 2", 0.0),
        Parameter::percent("Resonance 3", 0.0),
        Parameter::percent("Resonance 4", 0.0),
        Parameter::percent("Resonance 5", 0.0),
        Parameter::percent("Resonance 6", 0.0),
        Parameter::percent("Resonance 7", 0.0),
        Parameter::percent("Resonance 8", 0.0),
        Parameter::percent("Dry/Wet", 0.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
