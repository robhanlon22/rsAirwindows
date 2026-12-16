use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ResEQ",
    "rsreso",
    &[
        Parameter::new("Reso 1", 0.0),
        Parameter::new("Reso 2", 0.0),
        Parameter::new("Reso 3", 0.0),
        Parameter::new("Reso 4", 0.0),
        Parameter::new("Reso 5", 0.0),
        Parameter::new("Reso 6", 0.0),
        Parameter::new("Reso 7", 0.0),
        Parameter::new("Reso 8", 0.0),
        Parameter::new("Dry/Wet", 0.0),
    ],
);
