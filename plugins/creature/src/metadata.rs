use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Creature",
    &[
        Parameter::percent("Drive", 0.26),
        Parameter::percent("Depth", 0.26),
        Parameter::new("Invert/Dry/Wet", 1.0).bipolar_percent(),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
