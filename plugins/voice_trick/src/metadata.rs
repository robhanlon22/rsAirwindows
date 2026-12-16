use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("VoiceTrick", "rsvtrk", &[Parameter::new("Tone", 1.0)]);
