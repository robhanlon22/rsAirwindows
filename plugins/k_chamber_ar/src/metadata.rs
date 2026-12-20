use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "kChamberAR",
    &[
        Parameter::percent("Input", 1.0),
        Parameter::percent("Delay", 0.5),
        Parameter::percent("Feedback", 0.0),
        Parameter::percent("Low Cut", 0.0),
        Parameter::percent("Wetness", 0.5),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
