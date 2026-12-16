use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "PowerSag2",
    "rspsah",
    &[
        Parameter::new("Range", 0.3),
        Parameter::new("Inv/Wet", 0.5).linear(-1.0, 1.0),
    ],
);
