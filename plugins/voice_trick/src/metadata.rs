use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("VoiceTrick", &[Parameter::percent("Tone", 1.0)]);
