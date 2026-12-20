use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ZBandpass2",
    &[
        Parameter::new("Input", 0.1).gain_db(10_000.0, 4.0),
        Parameter::percent("Frequency", 0.5),
        Parameter::new("Output", 1.0).gain_db(10.0, 1.0),
        Parameter::new("Filter Depth", 0.5)
            .curve(|x| 4.0 * x.powf(2.0))
            .unit("stages"),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
