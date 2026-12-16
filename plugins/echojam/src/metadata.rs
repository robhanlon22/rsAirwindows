use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Echojam",
    "rsecho",
    &[
        Parameter::new("Select", 0.5).curve(|x| (x * 16.999).trunc()),
        Parameter::new("Regen", 0.5),
        Parameter::new("Speed", 0.5),
        Parameter::new("Dry/Wet", 0.5),
    ],
);
