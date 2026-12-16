use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Desk4",
    "rsdkti",
    &[
        Parameter::new("Overdrive", 0.27),
        Parameter::new("Hi Choke", 0.18),
        Parameter::new("Power Sag", 0.26),
        Parameter::new("Frequency", 0.54),
        Parameter::new("Output Trim", 0.84),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
