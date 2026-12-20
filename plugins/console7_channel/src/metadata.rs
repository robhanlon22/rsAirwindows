use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Console7Channel", &[Parameter::percent("Fader", 0.772)])
        .with_rate_dependent_latency(airwindows_dsp::resample::latency::<96000>, 48);
