use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "AutoPan",
    "rsautp",
    &[
        Parameter::new("Rate", 0.1),
        Parameter::new("Phase", 0.5),
        Parameter::new("Wide", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
