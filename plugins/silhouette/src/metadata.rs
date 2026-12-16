use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Silhouette", "rssilh", &[Parameter::new("Dry/Wet", 0.0)]);
