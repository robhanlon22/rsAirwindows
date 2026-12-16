use airwindows_dsp::{Metadata, reverb};

pub(super) const METADATA: Metadata =
    Metadata::stereo("kWoodRoom", "rskwdr", &reverb::positioned(0.25, 0.75));
