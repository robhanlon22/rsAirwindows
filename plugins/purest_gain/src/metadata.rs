use airwindows_dsp::{Metadata, Parameter};

pub(super) const GAIN: Parameter = Parameter::new("Gain", 0.5).linear(-40.0, 40.0).unit("dB");

pub(super) const METADATA: Metadata = Metadata::stereo(
    "PurestGain",
    "rspurg",
    &[GAIN, Parameter::new("Slow Fade", 1.0)],
);
