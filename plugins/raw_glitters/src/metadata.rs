use airwindows_dsp::{Metadata, Parameter, noise::RESOLUTIONS};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "RawGlitters",
    "rsragt",
    &[
        Parameter::new("Quant", 1.0).menu(RESOLUTIONS),
        Parameter::new("DeRez", 0.0),
    ],
)
.with_latency(1);
