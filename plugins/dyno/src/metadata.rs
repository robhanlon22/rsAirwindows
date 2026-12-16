use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Dyno",
    "rsdyno",
    &[Parameter::new("Input", 0.5).linear(-12.0, 12.0).unit("dB")],
);
