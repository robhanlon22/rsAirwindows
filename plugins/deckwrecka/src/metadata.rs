use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Deckwrecka", &[Parameter::percent("Bass Drive", 0.0)])
        .with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
