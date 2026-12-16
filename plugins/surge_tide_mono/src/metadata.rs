use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::mono(
    "SurgeTideMono",
    "rssurm",
    &[
        Parameter::new("Surge Node", 0.5),
        Parameter::new("Surge Rate", 0.3),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
