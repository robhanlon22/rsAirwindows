use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "DeEss",
    &[
        Parameter::percent("Intensity", 0.0),
        Parameter::new("Maximum Reduction", 0.5)
            .short("Max Reduction")
            .linear(-48.0, 0.0)
            .unit("dB"),
        Parameter::percent("Frequency", 0.5),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
