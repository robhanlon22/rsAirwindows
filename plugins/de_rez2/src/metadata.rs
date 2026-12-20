use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "DeRez2",
    &[
        Parameter::percent("Capture Rate", 1.0),
        Parameter::percent("Resolution", 1.0),
        Parameter::percent("Hardness", 1.0),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
