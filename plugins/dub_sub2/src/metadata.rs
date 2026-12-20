use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "DubSub2",
    &[
        Parameter::percent("Head Bump", 0.5),
        Parameter::new("Head Bump Frequency", 0.5)
            .short("Bump Freq")
            .curve(|x| x * x * 175.0 + 25.0)
            .unit("Hz"),
        Parameter::percent("Dry/Wet", 0.5),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
