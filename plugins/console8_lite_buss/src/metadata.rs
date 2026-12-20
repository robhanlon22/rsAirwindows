use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Console8LiteBuss", &[Parameter::percent("Fader", 0.5)])
        .with_rate_dependent_latency(
            airwindows_dsp::resample::latency_with_lookahead::<96000, 1>,
            48,
        );
