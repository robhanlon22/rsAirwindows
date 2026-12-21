use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Air2",
    &[
        Parameter::new("Hiss", 0.5).linear(-1.0, 1.0),
        Parameter::new("Glitter", 0.5).linear(-1.0, 1.0),
        Parameter::new("Air", 0.5).linear(-1.0, 1.0),
        Parameter::percent("Silk", 0.0),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::full_window_latency, 0);
