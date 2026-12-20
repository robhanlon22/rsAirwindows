use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Dattorro",
    &[
        Parameter::percent("Frequency", 0.5),
        Parameter::percent("Resonance", 0.5),
        Parameter::percent("Output", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
