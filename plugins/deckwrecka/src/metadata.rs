use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("Deckwrecka", "rsdkwr", &[Parameter::new("Wreck", 0.0)]);
