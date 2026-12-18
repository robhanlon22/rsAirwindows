use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Facet", &[Parameter::percent("Facet", 1.0)]);
