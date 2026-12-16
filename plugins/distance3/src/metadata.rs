use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Distance3",
    "rsdisv",
    &[
        Parameter::new("Distance", 0.5)
            .linear(0.0, 10.0)
            .unit("miles"),
        Parameter::new("Top dB", 0.5).linear(70.0, 140.0).unit("dB"),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
