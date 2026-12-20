use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "CrunchyGrooveWear",
    &[
        Parameter::new("Window Length", 0.064)
            .curve(|x| (x.powf(2.0) * 19.0 + 1.0) / 44.1)
            .unit("ms"),
        Parameter::new("Depth", 1.0).linear(0.0, 4.0).unit("stages"),
    ],
);
