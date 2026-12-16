use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "kGuitarHall",
    "rskgth",
    &[
        Parameter::new("Top dB", 0.5).linear(70.0, 140.0).unit("dB"),
        Parameter::new("Regen", 0.5),
        Parameter::new("DeRez", 1.0),
        Parameter::new("Predlay", 0.0),
        Parameter::new("Wetness", 0.25),
    ],
);
