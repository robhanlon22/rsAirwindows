use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "PowerSag2",
    &[
        Parameter::percent("Range", 0.3),
        Parameter::new("Difference/Dry/Sag", 0.5)
            .short("Diff/Dry/Sag")
            .bipolar_percent(),
    ],
);
