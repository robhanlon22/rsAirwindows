use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "DitherFloat",
    "rsdthf",
    &[
        Parameter::new("Offset", 0.0).curve(|x| (x * 32.0).trunc()),
        Parameter::new("Dither", 1.0),
    ],
);
