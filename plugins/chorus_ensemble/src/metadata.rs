use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ChorusEnsemble",
    &[
        Parameter::percent("Speed", 0.5),
        Parameter::percent("Range", 0.5),
        Parameter::percent("Dry/Wet", 0.8),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
