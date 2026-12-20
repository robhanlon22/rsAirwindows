use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Infinity2",
    &[
        Parameter::percent("Filter", 1.0),
        Parameter::percent("Size", 0.5),
        Parameter::percent("Damping", 0.0),
        Parameter::percent("Allpass", 1.0),
        Parameter::percent("Feedback", 1.0),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
