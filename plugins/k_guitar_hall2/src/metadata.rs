use airwindows_dsp::{Metadata, reverb};

pub(super) const METADATA: Metadata =
    Metadata::stereo("kGuitarHall2", "rskgti", &reverb::positioned(0.5, 0.5));
