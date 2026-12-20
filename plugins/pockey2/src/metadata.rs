use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Pockey2",
    &[
        Parameter::percent("Rate Reduction", 0.0),
        Parameter::new("Bit Depth", 0.66)
            .linear(4.0, 16.0)
            .unit("bits"),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
