use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "CrickBass",
    "rscrik",
    &[Parameter::new("Drive", 0.5), Parameter::new("Tone", 0.5)],
);
