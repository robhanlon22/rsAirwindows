use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "CloudCoat",
    "rscloc",
    &[
        Parameter::new("Select", 0.5).curve(|x| (x * 16.999).trunc()),
        Parameter::new("Sustain", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
