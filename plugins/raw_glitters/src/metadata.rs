use airwindows_dsp::{Metadata, Parameter, noise::RESOLUTIONS};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "RawGlitters",
    &[
        Parameter::new("Bit Depth", 1.0).menu(RESOLUTIONS),
        Parameter::percent("Resolution Loss", 0.0).short("Res Loss"),
    ],
)
.with_latency(1);
