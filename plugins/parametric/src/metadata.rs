use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Parametric",
    "rspara",
    &[
        Parameter::new("Tr Freq", 0.5),
        Parameter::new("Treble", 0.5),
        Parameter::new("Tr Reso", 0.5),
        Parameter::new("HM Freq", 0.5),
        Parameter::new("HighMid", 0.5),
        Parameter::new("HM Reso", 0.5),
        Parameter::new("LM Freq", 0.5),
        Parameter::new("LowMid", 0.5),
        Parameter::new("LM Reso", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
