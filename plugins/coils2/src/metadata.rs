use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Coils2",
    &[
        Parameter::percent("Saturation", 0.0),
        Parameter::new("Resonance", 0.0).curve(|x| 0.01 + x.powf(2.0) * 0.5),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
