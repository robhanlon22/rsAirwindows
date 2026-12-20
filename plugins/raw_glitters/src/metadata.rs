use airwindows_dsp::{Metadata, Parameter, noise::RESOLUTIONS};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "RawGlitters",
    &[
        Parameter::new("Bit Depth", 1.0).menu(RESOLUTIONS),
        Parameter::percent("Resolution Loss", 0.0).short("Res Loss"),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::raw_quantizer::latency, 1);
