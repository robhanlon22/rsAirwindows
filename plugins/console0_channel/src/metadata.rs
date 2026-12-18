use airwindows_dsp::{Metadata, Parameter, bit_shift};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Console0Channel",
    &[
        bit_shift::volume("Volume"),
        Parameter::new("Pan", 0.5).bipolar_percent(),
    ],
);
