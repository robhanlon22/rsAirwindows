use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "StereoEnsemble",
    "rssten",
    &[Parameter::new("Depth", 0.5), Parameter::new("FXlevel", 1.0)],
);
