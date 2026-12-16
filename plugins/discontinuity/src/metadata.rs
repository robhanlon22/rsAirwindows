use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Discontinuity",
    "rsdisc",
    &[Parameter::new("Top dB", 0.5).linear(70.0, 140.0).unit("dB")],
);
