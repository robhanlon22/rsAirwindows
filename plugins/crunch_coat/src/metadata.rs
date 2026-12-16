use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "CrunchCoat",
    "rscrco",
    &[
        Parameter::new("Select", 0.5).curve(|x| (x * 16.999).trunc()),
        Parameter::new("Regen", 0.0),
        Parameter::new("DeRez", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
