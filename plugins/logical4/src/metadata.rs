use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Logical4",
    &[
        Parameter::new("Threshold", 0.5)
            .linear(-20.0, 20.0)
            .unit("dB"),
        Parameter::new("Ratio", 0.2)
            .curve(|x| x * x * 15.0 + 1.0)
            .unit(":1"),
        Parameter::new("Speed", 0.192_020_21)
            .curve(|x| x * x * 99.0 + 1.0)
            .unit("ms"),
        Parameter::new("Makeup Gain", 0.5)
            .linear(-20.0, 20.0)
            .unit("dB"),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
