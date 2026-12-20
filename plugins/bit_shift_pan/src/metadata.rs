use airwindows_dsp::{Metadata, Parameter, bit_shift};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BitShiftPan",
    &[
        bit_shift::volume("Volume"),
        Parameter::new("Pan", 0.5).bipolar_percent(),
    ],
)
.with_tail(|_| 0);
