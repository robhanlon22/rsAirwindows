use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ZAcidLowpass",
    &[
        Parameter::percent("Cutoff", 0.5),
        Parameter::percent("Over", 0.0),
        Parameter::percent("Under", 1.0),
        Parameter::percent("Meltdown", 0.0),
        Parameter::new("Drive", 0.1).gain_db(10_000.0, 4.0),
        Parameter::new("Output", 1.0).decibels(),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
