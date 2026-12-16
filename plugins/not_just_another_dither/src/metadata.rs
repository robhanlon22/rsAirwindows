use airwindows_dsp::{Metadata, Parameter, noise::RESOLUTIONS};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "NotJustAnotherDither",
    "rsnjad",
    &[
        Parameter::new("Quant", 1.0).menu(RESOLUTIONS),
        Parameter::new("DeRez", 0.0),
    ],
);
