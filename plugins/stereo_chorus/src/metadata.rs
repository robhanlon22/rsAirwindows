use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "StereoChorus",
    "rsschs",
    &[Parameter::new("Speed", 0.0), Parameter::new("Depth", 0.0)],
);
