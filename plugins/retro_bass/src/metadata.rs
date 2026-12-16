use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("RetroBass", "rsrtbs", &[Parameter::new("Freq", 0.5)]);
