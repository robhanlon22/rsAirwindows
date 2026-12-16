use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Lowpass2",
    "rslowt",
    &[
        Parameter::new("Lowpass", 0.0),
        Parameter::new("Sft/Hrd", 0.5).linear(-1.0, 1.0),
        Parameter::new("Poles", 0.25).linear(0.0, 4.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
