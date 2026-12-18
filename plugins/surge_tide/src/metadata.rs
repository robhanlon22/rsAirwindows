use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "SurgeTide",
    &[
        Parameter::percent("Surge Node", 0.5),
        Parameter::percent("Surge Rate", 0.3),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
