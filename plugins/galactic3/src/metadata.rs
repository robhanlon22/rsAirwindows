use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Galactic3",
    &[
        Parameter::percent("Replace", 0.5),
        Parameter::percent("Brightness", 0.5),
        Parameter::percent("Detune", 0.5),
        Parameter::percent("Rate Reduction", 1.0),
        Parameter::percent("Bigness", 1.0),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
