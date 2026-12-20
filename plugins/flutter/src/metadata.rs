use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Flutter", &[Parameter::percent("Flutter", 0.0)])
        .with_rate_dependent_latency(airwindows_dsp::delay::modulation::playback_latency, 0);
