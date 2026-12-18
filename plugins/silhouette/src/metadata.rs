use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Silhouette", &[Parameter::percent("Dry/Wet", 0.0)]);
