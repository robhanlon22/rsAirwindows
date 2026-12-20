use airwindows_dsp::{Metadata, Parameter, distortion::MODES};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Focus",
    &[
        Parameter::new("Boost", 0.0).linear(0.0, 12.0).unit("dB"),
        Parameter::percent("Focus", 0.5),
        Parameter::new("Mode", 0.5).menu(MODES),
        Parameter::new("Output", 1.0).decibels(),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
