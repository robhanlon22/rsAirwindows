use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "XBandpass",
    &[
        Parameter::new("Input Gain", 0.5)
            .curve(|x| 80.0 * (x + 0.5).log10())
            .unit("dB"),
        Parameter::new("Target Frequency", 0.5)
            .short("Target Freq")
            .curve(|x| (x.powf(4.0) * 20_000.0).max(2.205))
            .unit("Hz"),
        Parameter::new("Filter Depth", 0.0)
            .linear(1.0, 5.0)
            .unit("stages"),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
