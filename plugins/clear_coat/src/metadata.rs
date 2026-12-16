use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ClearCoat",
    "rsclco",
    &[
        Parameter::new("Select", 0.5).curve(|x| (x * 16.999).trunc()),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
