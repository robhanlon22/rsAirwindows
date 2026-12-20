use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Noise",
    &[
        Parameter::percent("High Cut", 0.5),
        Parameter::percent("Low Cut", 0.5),
        Parameter::percent("Noise Shape", 0.5),
        Parameter::percent("Decay", 1.0),
        Parameter::percent("Distance", 0.0),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
