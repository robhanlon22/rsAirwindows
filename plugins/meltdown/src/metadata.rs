use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Meltdown", &[Parameter::percent("Dry/Wet", 0.0)]).with_tail(|_| 0);
