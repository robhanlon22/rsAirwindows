use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Sidepass", "rssidp", &[Parameter::new("Cutoff", 0.0)]);
