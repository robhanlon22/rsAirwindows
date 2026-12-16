use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "MatrixVerb",
    "rsmxvb",
    &[
        Parameter::new("Filter", 1.0),
        Parameter::new("Damping", 0.0),
        Parameter::new("Speed", 0.0),
        Parameter::new("Vibrato", 0.0),
        Parameter::new("RmSize", 0.5),
        Parameter::new("Flavor", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
