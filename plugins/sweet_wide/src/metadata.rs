use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "SweetWide",
    &[
        Parameter::percent("Soar", 0.0),
        Parameter::percent("Width", 0.5),
    ],
);
