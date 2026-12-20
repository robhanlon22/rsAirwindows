use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Reverb",
    &[
        Parameter::percent("Size", 0.5),
        Parameter::percent("Wet", 0.5),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
