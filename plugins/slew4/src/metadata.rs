use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Slew4", "rsslw4", &[Parameter::new("Compres", 0.5)]).with_latency(2);
