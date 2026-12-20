use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ToVinyl4",
    &[
        Parameter::new("Mid Highpass", 0.203419)
            .curve(|x| x * x * 290.0 + 10.0)
            .unit("Hz"),
        Parameter::new("Side Highpass", 0.3424051)
            .curve(|x| x * x * 290.0 + 10.0)
            .unit("Hz"),
        Parameter::percent("High Limit", 0.32),
        Parameter::percent("Groove Wear", 0.064),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
