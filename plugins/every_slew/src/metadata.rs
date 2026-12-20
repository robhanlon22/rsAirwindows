use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "EverySlew",
    &[
        Parameter::percent("Slew", 0.0),
        Parameter::new("Depth", 1.0)
            .curve(|x| 10.0 - ((1.0 - x) * 9.99).trunc())
            .unit("stages"),
        Parameter::percent("Halo", 0.16),
        Parameter::new("Invert/Dry/Wet", 1.0).bipolar_percent(),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
