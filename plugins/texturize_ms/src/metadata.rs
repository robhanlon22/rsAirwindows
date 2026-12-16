use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "TexturizeMS",
    "rstexu",
    &[
        Parameter::new("BrightM", 0.5),
        Parameter::new("PunchyM", 0.5),
        Parameter::new("DryWetM", 0.5),
        Parameter::new("BrightS", 0.5),
        Parameter::new("PunchyS", 0.5),
        Parameter::new("DryWetS", 0.5),
    ],
);
