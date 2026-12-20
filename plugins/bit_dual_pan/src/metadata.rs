use airwindows_dsp::{Metadata, Parameter, bit_shift};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BitDualPan",
    &[
        bit_shift::volume("Left Volume"),
        Parameter::new("Left Pan", 0.0).bipolar_percent(),
        bit_shift::volume("Right Volume"),
        Parameter::new("Right Pan", 1.0).bipolar_percent(),
    ],
)
.with_tail(|_| 0);
