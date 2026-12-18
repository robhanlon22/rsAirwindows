use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo("Zoom", &[Parameter::percent("Zoom", 0.5)]);
