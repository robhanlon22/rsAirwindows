use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("TapeBias", "rstpbs", &[Parameter::new("Bias", 0.5)]);
