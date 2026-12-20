use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Verbity2",
    &[
        Parameter::percent("Room Size", 0.5),
        Parameter::percent("Sustain", 0.5),
        Parameter::percent("Mulch", 0.5),
        Parameter::percent("Wetness", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
