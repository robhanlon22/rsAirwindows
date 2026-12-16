use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("kCathedral", "rskcth", &[Parameter::new("Wetness", 1.0)]);
