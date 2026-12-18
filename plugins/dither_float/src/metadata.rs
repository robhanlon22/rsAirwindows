use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "DitherFloat",
    &[
        Parameter::new("Offset Exponent", 0.0)
            .short("Offset Exp")
            .curve(|x| (x * 32.0).trunc()),
        Parameter::percent("Dither", 1.0),
    ],
);
