use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ADT",
    "rsaadt",
    &[
        Parameter::new("Headrm", 0.5).linear(0.0, 2.0),
        Parameter::new("A Delay", 0.5),
        Parameter::new("A Level", 0.5).linear(-1.0, 1.0),
        Parameter::new("B Delay", 0.5),
        Parameter::new("B Level", 0.5).linear(-1.0, 1.0),
        Parameter::new("Output", 0.5).linear(0.0, 2.0),
    ],
);
