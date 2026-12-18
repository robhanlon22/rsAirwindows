use airwindows_dsp::{Metadata, Parameter, noise::RESOLUTIONS};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Beam",
    &[
        Parameter::new("Bit Depth", 1.0).menu(RESOLUTIONS),
        Parameter::percent("Focus", 0.5),
        Parameter::percent("Resolution Loss", 0.0).short("Res Loss"),
    ],
);
