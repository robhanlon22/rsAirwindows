use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "DubCenter",
    "rsdbct",
    &[
        Parameter::new("TGrind", 0.9),
        Parameter::new("Grd/Out", 0.5).linear(-1.0, 1.0),
        Parameter::new("XOver", 0.74),
        Parameter::new("BsDrive", 1.0),
        Parameter::new("BsVoice", 0.95),
        Parameter::new("BassOut", 0.5).linear(-1.0, 1.0),
        Parameter::new("SbDrive", 0.2),
        Parameter::new("SbVoice", 0.2),
        Parameter::new("SubOut", 0.5).linear(-1.0, 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
