use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "WoodenChest",
    "rswdch",
    &[
        Parameter::new("Select", 0.0).curve(|x| (x * 16.999).trunc()),
        Parameter::new("Reso", 0.5),
        Parameter::new("Depth", 0.5),
    ],
);
