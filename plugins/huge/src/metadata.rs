use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Huge",
    "rshuge",
    &[Parameter::new("Huge", 0.2), Parameter::new("Nasty", 0.2)],
);
