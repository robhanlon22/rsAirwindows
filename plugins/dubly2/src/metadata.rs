use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Dubly2",
    "rsdblz",
    &[
        Parameter::new("EncAmnt", 0.5),
        Parameter::new("EncFreq", 0.5),
        Parameter::new("TapeDrv", 0.0),
        Parameter::new("DecAmnt", 0.5),
        Parameter::new("DecFreq", 0.5),
        Parameter::new("Out Pad", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
