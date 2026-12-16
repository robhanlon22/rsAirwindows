use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Fracture2",
    "rsfrad",
    &[
        Parameter::new("Drive", 0.1),
        Parameter::new("Fractre", 0.0).curve(|x| (x * 8.0).trunc()),
        Parameter::new("Thresh", 0.5),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
