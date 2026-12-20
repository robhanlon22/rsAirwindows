use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "TapeDelay2",
    &[
        Parameter::percent("Time", 1.0),
        Parameter::percent("Feedback", 0.0),
        Parameter::percent("Frequency", 0.5),
        Parameter::percent("Resonance", 0.0),
        Parameter::percent("Flutter", 0.0),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
