use airwindows_dsp::{Metadata, Parameter};

pub(super) const GAIN: Parameter = Parameter::new("Gain", 0.5).linear(-40.0, 40.0).unit("dB");

pub(super) const METADATA: Metadata =
    Metadata::stereo("PurestFade", "rspurf", &[GAIN, Parameter::new("Fade", 1.0)]);
