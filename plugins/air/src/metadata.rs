use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Air",
    "rsaiyr",
    &[
        Parameter::new("22K tap", 0.5).linear(-1.0, 1.0),
        Parameter::new("15K tap", 0.5).linear(-1.0, 1.0),
        Parameter::new("11K tap", 0.5).linear(-1.0, 1.0),
        Parameter::new("filters Q", 0.0),
        Parameter::new("Output Level", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
