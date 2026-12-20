use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Console8LiteBuss", &[Parameter::percent("Fader", 0.5)])
        .with_rate_dependent_latency(airwindows_dsp::resample::aligned_latency::<96000>, 48);
