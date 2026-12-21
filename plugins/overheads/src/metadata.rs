use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Overheads",
    &[
        Parameter::percent("Compression", 0.0),
        Parameter::percent("Sharpness", 0.5),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::full_window_latency, 0);
