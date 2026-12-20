use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Air",
    &[
        Parameter::new("22 kHz Tap", 0.5).linear(-1.0, 1.0),
        Parameter::new("15 kHz Tap", 0.5).linear(-1.0, 1.0),
        Parameter::new("11 kHz Tap", 0.5).linear(-1.0, 1.0),
        Parameter::percent("Filter Q", 0.0),
        Parameter::new("Output Level", 1.0).decibels(),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
