use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("DustBunny", &[Parameter::percent("Dropouts", 0.0)])
        .with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
