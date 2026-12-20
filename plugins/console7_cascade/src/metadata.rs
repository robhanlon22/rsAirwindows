use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Console7Cascade", &[Parameter::percent("Cascade", 0.39)])
        .with_rate_dependent_latency(airwindows_dsp::resample::latency::<96000>, 48);
