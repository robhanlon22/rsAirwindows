use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BassKit",
    &[
        Parameter::percent("Drive", 0.5),
        Parameter::percent("Voicing", 0.5),
        Parameter::new("Bass Output", 0.5).linear(-1.0, 1.0),
        Parameter::new("Sub Output", 0.5).linear(-1.0, 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
