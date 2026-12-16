use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "TapeFat",
    "rstayp",
    &[
        Parameter::new("Lean/Ft", 1.0).linear(-1.0, 1.0),
        Parameter::new("Depth", 0.0)
            .curve(|x| (x * 29.0 + 3.0).floor())
            .unit("taps"),
    ],
);
