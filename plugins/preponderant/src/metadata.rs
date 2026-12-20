use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Preponderant",
    &[
        Parameter::percent("Narrow Frequency", 0.25),
        Parameter::percent("Medium Frequency", 0.5),
        Parameter::percent("Wide Frequency", 0.75),
        Parameter::new("Narrow Band Q", 0.5).curve(|x| x.powf(3.0) * 8.0 + 0.33),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
