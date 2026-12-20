use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Slew4", &[Parameter::percent("Slew Reduction", 0.5)])
        .with_rate_dependent_latency(airwindows_dsp::slew::lookahead, 2);
