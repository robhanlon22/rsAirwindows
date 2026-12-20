use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Sinew", &[Parameter::percent("Sinew", 0.5)])
        .with_rate_dependent_latency(airwindows_dsp::oversampling::midpoint_latency, 24);
