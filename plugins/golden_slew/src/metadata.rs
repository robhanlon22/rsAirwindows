use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("GoldenSlew", &[Parameter::percent("Slew", 0.0)])
        .with_rate_dependent_latency(airwindows_dsp::resample::latency::<192000>, 48);
