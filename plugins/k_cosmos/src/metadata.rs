use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "kCosmos",
    &[
        Parameter::percent("Feedback", 0.5),
        Parameter::percent("Rate Reduction", 1.0),
        Parameter::percent("Filter", 0.5),
        Parameter::percent("Early Reflections", 0.5).short("Early Ref"),
        Parameter::percent("Predelay", 0.0),
        Parameter::percent("Dry/Wet", 0.5),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
