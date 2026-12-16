use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "SurgeTide",
    "rssurg",
    &[
        Parameter::new("SurgeNode", 0.5),
        Parameter::new("SurgeRate", 0.3),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
