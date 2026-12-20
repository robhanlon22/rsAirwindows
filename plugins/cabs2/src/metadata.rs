use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Cabs2",
    &[
        Parameter::percent("Lowpass", 1.0),
        Parameter::percent("Highpass", 0.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
