use airwindows_dsp::{Metadata, Parameter, console::mackity::INPUT_TRIM};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "MackEQ",
    &[
        INPUT_TRIM,
        Parameter::percent("High", 0.5),
        Parameter::percent("Low", 0.5),
        Parameter::new("Output Pad", 1.0).decibels(),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
