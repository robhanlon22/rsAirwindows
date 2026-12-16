use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Facet", "rsfcet", &[Parameter::new("Facet", 1.0)]);
