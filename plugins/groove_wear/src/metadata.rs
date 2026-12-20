use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "GrooveWear",
    &[
        Parameter::new("Window Length", 0.064)
            .curve(|x| (x.powf(2.0) * 19.0 + 1.0) / 44.1)
            .unit("ms"),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
