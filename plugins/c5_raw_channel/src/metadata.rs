use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("C5RawChannel", &[Parameter::percent("Centering", 0.0)])
        .with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
