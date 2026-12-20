use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BrightAmbience2",
    &[
        Parameter::percent("Start", 0.2),
        Parameter::percent("Length", 0.2),
        Parameter::percent("Feedback", 0.0),
        Parameter::percent("Dry/Wet", 0.5),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
