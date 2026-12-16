use airwindows_dsp::{Metadata, Parameter, noise::RESOLUTIONS};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Beam",
    "rsbeam",
    &[
        Parameter::new("Quant", 1.0).menu(RESOLUTIONS),
        Parameter::new("Focus", 0.5),
        Parameter::new("DeRez", 0.0),
    ],
);
