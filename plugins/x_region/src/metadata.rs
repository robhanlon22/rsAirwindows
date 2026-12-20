use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "XRegion",
    &[
        Parameter::new("Input Gain", 0.5)
            .curve(|x| 80.0 * (x + 0.5).log10())
            .unit("dB"),
        Parameter::new("First Frequency", 0.5)
            .short("First Freq")
            .curve(|x| (x.powf(3.0) * 20_000.0).max(3.969))
            .unit("Hz"),
        Parameter::new("Last Frequency", 0.5)
            .curve(|x| (x.powf(3.0) * 20_000.0).max(3.969))
            .unit("Hz"),
        Parameter::new("Filter Depth", 0.0)
            .linear(1.0, 5.0)
            .unit("stages"),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
