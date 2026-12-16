use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "uLawEncode",
    "rsulec",
    &[Parameter::new("Gain", 1.0), Parameter::new("Dry/Wet", 1.0)],
);
