use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Tape",
    &[
        Parameter::new("Slam", 0.5)
            .curve(|x| (x - 0.5) * 24.0)
            .unit("dB"),
        Parameter::percent("Bump", 0.5),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
