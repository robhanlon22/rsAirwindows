use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "DubSub2",
    "rsdbsc",
    &[
        Parameter::new("HeadBmp", 0.5),
        Parameter::new("HeadFrq", 0.5)
            .curve(|x| x * x * 175.0 + 25.0)
            .unit("Hz"),
        Parameter::new("Dry/Wet", 0.5),
    ],
);
