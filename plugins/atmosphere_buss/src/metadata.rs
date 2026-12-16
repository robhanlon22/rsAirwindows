use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("AtmosphereBuss", "rsatbs", &[Parameter::new("Input", 1.0)]);
